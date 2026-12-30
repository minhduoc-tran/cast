// Each invocation owns one request or WebSocket. JSON lines travel over
// anonymous pipes, never shell arguments, logs or temporary request files.
package main

import (
	"bufio"
	"context"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"sort"
	"strings"
	"sync"
	"time"
	"unicode/utf8"

	"github.com/gorilla/websocket"
)

const maxBody = 4 << 20

type request struct {
	Kind, URL, Method, Headers, Token, Body, Params string
	Variables, Operation, RPC, ProtoFile            string
	TLS, Discover                                   bool
	Timeout                                         int
}

type event struct {
	Type    string   `json:"type"`
	Status  string   `json:"status,omitempty"`
	Body    string   `json:"body,omitempty"`
	Headers string   `json:"headers,omitempty"`
	Failed  bool     `json:"failed,omitempty"`
	Size    int      `json:"size,omitempty"`
	Millis  int64    `json:"millis"`
	Methods []string `json:"methods,omitempty"`
}

type emitFunc func(event)

func main() {
	input := bufio.NewScanner(os.Stdin)
	input.Buffer(nil, 16<<20)
	output := json.NewEncoder(os.Stdout)
	output.SetEscapeHTML(false)
	start := time.Now()
	var mu sync.Mutex
	emit := func(e event) {
		mu.Lock()
		defer mu.Unlock()
		e.Millis = time.Since(start).Milliseconds()
		if output.Encode(e) != nil {
			os.Exit(1)
		}
	}
	var r request
	if !input.Scan() || json.Unmarshal(input.Bytes(), &r) != nil {
		emit(event{Type: "error", Failed: true, Body: "Invalid request or request over 16 MiB."})
		return
	}
	if err := run(r, input, emit); err != nil {
		emit(event{Type: "error", Failed: true, Body: err.Error()})
	}
}

func run(r request, input *bufio.Scanner, emit emitFunc) error {
	if r.Timeout < 1 || r.Timeout > 300 {
		r.Timeout = 30
	}
	ctx, cancel := context.WithTimeout(context.Background(), time.Duration(r.Timeout)*time.Second)
	defer cancel()
	headers := make(http.Header)
	for i, line := range strings.Split(r.Headers, "\n") {
		line = strings.TrimSpace(line)
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		key, value, ok := strings.Cut(line, ":")
		key = strings.TrimSpace(key)
		if !ok || key == "" || strings.ContainsAny(key, " \t\r") || strings.Contains(value, "\r") {
			return fmt.Errorf("invalid header on line %d, expected Name: value", i+1)
		}
		headers.Add(key, strings.TrimSpace(value))
	}
	if r.Token != "" {
		if headers.Get("Authorization") != "" {
			return errors.New("use either the token field or the Authorization header")
		}
		headers.Set("Authorization", "Bearer "+strings.TrimSpace(r.Token))
	}
	if r.Kind == "grpc" {
		return rpc(ctx, r, headers, emit)
	}
	u, err := url.Parse(strings.TrimSpace(r.URL))
	if err != nil || u.Hostname() == "" || u.User != nil {
		return errors.New("enter a full URL with a host and no embedded credentials")
	}
	if r.Kind == "websocket" {
		if u.Scheme != "ws" && u.Scheme != "wss" {
			return errors.New("use ws:// or wss:// for WebSocket")
		}
		return socket(ctx, u.String(), headers, input, emit)
	}
	if u.Scheme != "http" && u.Scheme != "https" {
		return errors.New("use http:// or https:// for HTTP and GraphQL")
	}
	switch r.Kind {
	case "graphql":
		if strings.TrimSpace(r.Body) == "" {
			return errors.New("enter a GraphQL query or mutation")
		}
		payload := map[string]any{"query": r.Body}
		if strings.TrimSpace(r.Variables) != "" {
			vars := strings.TrimSpace(r.Variables)
			if !json.Valid([]byte(vars)) || vars[0] != '{' {
				return errors.New("variables must be a JSON object")
			}
			payload["variables"] = json.RawMessage(vars)
		}
		if r.Operation != "" {
			payload["operationName"] = r.Operation
		}
		body, err := json.Marshal(payload)
		if err != nil {
			return err
		}
		r.Body = string(body)
		r.Method = "POST"
		if headers.Get("Accept") == "" {
			headers.Set("Accept", "application/graphql-response+json, application/json")
		}
	case "http":
		for i, pair := range strings.Split(r.Params, "\n") {
			if strings.TrimSpace(pair) == "" {
				continue
			}
			k, v, ok := strings.Cut(pair, "=")
			if !ok || strings.TrimSpace(k) == "" {
				return fmt.Errorf("invalid parameter on line %d, expected key=value", i+1)
			}
			if u.RawQuery != "" {
				u.RawQuery += "&"
			}
			u.RawQuery += url.QueryEscape(strings.TrimSpace(k)) + "=" + url.QueryEscape(v)
		}
	default:
		return errors.New("unknown protocol")
	}
	if headers.Get("Content-Type") == "" && json.Valid([]byte(r.Body)) {
		headers.Set("Content-Type", "application/json")
	}
	req, err := http.NewRequestWithContext(ctx, r.Method, u.String(), strings.NewReader(r.Body))
	if err != nil {
		return err
	}
	req.Header = headers
	if headers.Get("Host") != "" {
		req.Host = headers.Get("Host")
	}
	// Show redirects as responses, rather than resending user headers elsewhere.
	client := http.Client{CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}
	resp, err := client.Do(req)
	if err != nil {
		return err
	}
	defer resp.Body.Close()
	data, err := io.ReadAll(io.LimitReader(resp.Body, maxBody+1))
	if err != nil {
		return err
	}
	if len(data) > maxBody {
		return errors.New("response exceeds the 4 MiB display limit")
	}
	failed := resp.StatusCode >= 400
	status := resp.Status
	if r.Kind == "graphql" {
		var result struct{ Errors []json.RawMessage }
		if json.Unmarshal(data, &result) == nil && len(result.Errors) > 0 {
			failed = true
			status += fmt.Sprintf(" · %d GraphQL error(s)", len(result.Errors))
		}
	}
	text := string(data)
	if !utf8.Valid(data) {
		text = "Base64\n" + base64.StdEncoding.EncodeToString(data)
	}
	emit(event{Type: "response", Status: status, Headers: formatHeaders(resp.Header), Body: text, Size: len(data), Failed: failed})
	return nil
}

func formatHeaders(h map[string][]string) string {
	var lines []string
	for k, values := range h {
		for _, v := range values {
			if strings.HasSuffix(strings.ToLower(k), "-bin") {
				v = base64.StdEncoding.EncodeToString([]byte(v))
			}
			lines = append(lines, k+": "+v)
		}
	}
	sort.Strings(lines)
	return strings.Join(lines, "\n")
}

// The timeout is for the upgrade only. The socket stays open until closed.
func socket(ctx context.Context, address string, headers http.Header, input *bufio.Scanner, emit emitFunc) error {
	conn, resp, err := websocket.DefaultDialer.DialContext(ctx, address, headers)
	if err != nil {
		if resp != nil {
			return fmt.Errorf("%s · %w", resp.Status, err)
		}
		return err
	}
	defer conn.Close()
	conn.SetReadLimit(maxBody)
	emit(event{Type: "open", Status: "Connected", Headers: formatHeaders(resp.Header)})
	go func() {
		for input.Scan() {
			var command struct {
				Send  string
				Close bool
			}
			if json.Unmarshal(input.Bytes(), &command) != nil || command.Close {
				break
			}
			conn.SetWriteDeadline(time.Now().Add(15 * time.Second))
			if err := conn.WriteMessage(websocket.TextMessage, []byte(command.Send)); err != nil {
				conn.Close()
				return
			}
			emit(event{Type: "sent", Body: command.Send, Size: len(command.Send)})
		}
		conn.WriteControl(websocket.CloseMessage, websocket.FormatCloseMessage(websocket.CloseNormalClosure, ""), time.Now().Add(time.Second))
		conn.Close()
	}()
	for {
		kind, data, err := conn.ReadMessage()
		if err != nil {
			if websocket.IsCloseError(err, websocket.CloseNormalClosure, websocket.CloseGoingAway) {
				emit(event{Type: "closed", Status: "Disconnected"})
				return nil
			}
			return err
		}
		text := string(data)
		if kind == websocket.BinaryMessage {
			text = "Base64 · " + base64.StdEncoding.EncodeToString(data)
		}
		emit(event{Type: "received", Body: text, Size: len(data)})
	}
}
