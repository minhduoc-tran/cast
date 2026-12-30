// Local-only servers shared by the Swift integration checks.
package main

import (
	"encoding/json"
	"fmt"
	"io"
	"net"
	"net/http"
	"os"
	"time"

	"github.com/gorilla/websocket"
	"google.golang.org/grpc"
	"google.golang.org/grpc/health"
	healthpb "google.golang.org/grpc/health/grpc_health_v1"
	"google.golang.org/grpc/reflection"
)

func listener() net.Listener {
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		panic(err)
	}
	return l
}
func main() {
	web, rpc := listener(), listener()
	server := grpc.NewServer()
	check := health.NewServer()
	check.SetServingStatus("cast", healthpb.HealthCheckResponse_SERVING)
	healthpb.RegisterHealthServer(server, check)
	reflection.Register(server)
	go server.Serve(rpc)
	mux := http.NewServeMux()
	mux.HandleFunc("/echo", func(w http.ResponseWriter, r *http.Request) {
		data, _ := io.ReadAll(r.Body)
		w.Header().Set("X-Cast", "ok")
		w.WriteHeader(201)
		json.NewEncoder(w).Encode(map[string]string{"method": r.Method, "type": r.Header.Get("Content-Type"), "query": r.URL.Query().Get("name"), "auth": r.Header.Get("Authorization"), "custom": r.Header.Get("X-Custom"), "body": string(data)})
	})
	mux.HandleFunc("/graphql", func(w http.ResponseWriter, r *http.Request) {
		var req struct {
			OperationName, Query string
			Variables            map[string]string
		}
		json.NewDecoder(r.Body).Decode(&req)
		if r.Method != "POST" || req.Query == "" || req.OperationName != "GetUser" || req.Variables["id"] != "42" {
			io.WriteString(w, `{"errors":[{"message":"bad input"}]}`)
		} else {
			io.WriteString(w, `{"data":{"user":{"id":"42","name":"Cast"}}}`)
		}
	})
	mux.HandleFunc("/socket", func(w http.ResponseWriter, r *http.Request) {
		up := websocket.Upgrader{}
		c, err := up.Upgrade(w, r, nil)
		if err != nil {
			return
		}
		defer c.Close()
		for {
			kind, data, err := c.ReadMessage()
			if err != nil {
				return
			}
			if c.WriteMessage(kind, data) != nil {
				return
			}
		}
	})
	mux.HandleFunc("/wait", func(w http.ResponseWriter, r *http.Request) {
		select {
		case <-r.Context().Done():
		case <-time.After(10 * time.Second):
		}
	})
	mux.HandleFunc("/big", func(w http.ResponseWriter, r *http.Request) { w.Write(make([]byte, (4<<20)+1)) })
	mux.HandleFunc("/redirect", func(w http.ResponseWriter, r *http.Request) { http.Redirect(w, r, "/echo", 302) })
	if err := os.WriteFile(os.Args[1], []byte(fmt.Sprintf("%s %s", web.Addr(), rpc.Addr())), 0600); err != nil {
		panic(err)
	}
	http.Serve(web, mux)
}
