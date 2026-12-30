package main

import (
	"context"
	"crypto/tls"
	"errors"
	"fmt"
	"net"
	"net/http"
	"path/filepath"
	"strings"

	"github.com/fullstorydev/grpcurl"
	"github.com/golang/protobuf/proto"
	"github.com/jhump/protoreflect/desc"
	"github.com/jhump/protoreflect/grpcreflect"
	"google.golang.org/grpc"
	"google.golang.org/grpc/codes"
	"google.golang.org/grpc/credentials"
	"google.golang.org/grpc/credentials/insecure"
	"google.golang.org/grpc/metadata"
	"google.golang.org/grpc/status"
)

func rpc(ctx context.Context, r request, h http.Header, emit emitFunc) error {
	address := strings.TrimSpace(r.URL)
	host, port, err := net.SplitHostPort(address)
	if err != nil || host == "" || port == "" || strings.Contains(address, "/") {
		return errors.New("enter a gRPC address as host:port, then select TLS if needed")
	}
	var transport credentials.TransportCredentials = insecure.NewCredentials()
	if r.TLS {
		transport = credentials.NewTLS(&tls.Config{MinVersion: tls.VersionTLS12})
	}
	conn, err := grpc.NewClient("passthrough:///"+address, grpc.WithTransportCredentials(transport))
	if err != nil {
		return err
	}
	defer conn.Close()
	var headers []string
	for k, vs := range h {
		for _, v := range vs {
			headers = append(headers, strings.ToLower(k)+": "+v)
		}
	}
	var source grpcurl.DescriptorSource
	if r.ProtoFile != "" {
		source, err = grpcurl.DescriptorSourceFromProtoFiles([]string{filepath.Dir(r.ProtoFile)}, filepath.Base(r.ProtoFile))
		if err != nil {
			return err
		}
	} else {
		refCtx := metadata.NewOutgoingContext(ctx, grpcurl.MetadataFromHeaders(headers))
		client := grpcreflect.NewClientAuto(refCtx, conn)
		defer client.Reset()
		source = grpcurl.DescriptorSourceFromServer(ctx, client)
	}
	if r.Discover {
		services, err := grpcurl.ListServices(source)
		if err != nil {
			return fmt.Errorf("cannot list services, select a .proto file if reflection is unavailable: %w", err)
		}
		var methods []string
		for _, svc := range services {
			if strings.HasPrefix(svc, "grpc.reflection.") {
				continue
			}
			names, err := grpcurl.ListMethods(source, svc)
			if err != nil {
				return err
			}
			for _, name := range names {
				methods = append(methods, svc+"/"+strings.TrimPrefix(name, svc+"."))
			}
		}
		if len(methods) == 0 {
			return errors.New("no RPC methods found")
		}
		emit(event{Type: "methods", Methods: methods, Status: fmt.Sprintf("%d methods", len(methods)), Body: strings.Join(methods, "\n")})
		return nil
	}
	if strings.TrimSpace(r.RPC) == "" {
		return errors.New("choose or enter a service/method")
	}
	parser, format, err := grpcurl.RequestParserAndFormatter(grpcurl.FormatJSON, source, strings.NewReader(r.Body), grpcurl.FormatOptions{})
	if err != nil {
		return err
	}
	ctx, cancel := context.WithCancel(ctx)
	defer cancel()
	handler := &rpcHandler{format: format, emit: emit, cancel: cancel}
	err = grpcurl.InvokeRPC(ctx, source, conn, strings.TrimPrefix(r.RPC, "/"), headers, handler, parser.Next)
	if handler.err != nil {
		return handler.err
	}
	return err
}

type rpcHandler struct {
	format  grpcurl.Formatter
	emit    emitFunc
	cancel  context.CancelFunc
	headers string
	size    int
	err     error
}

func (*rpcHandler) OnResolveMethod(*desc.MethodDescriptor) {}
func (*rpcHandler) OnSendHeaders(metadata.MD)              {}
func (h *rpcHandler) OnReceiveHeaders(md metadata.MD)      { h.headers = formatHeaders(md) }
func (h *rpcHandler) OnReceiveResponse(message proto.Message) {
	body, err := h.format(message)
	h.size += len(body)
	if h.size > maxBody {
		err = errors.New("RPC response exceeds the 4 MiB display limit")
	}
	if err != nil {
		h.err = err
		h.cancel()
		return
	}
	h.emit(event{Type: "rpc", Body: body, Size: len(body)})
}
func (h *rpcHandler) OnReceiveTrailers(s *status.Status, md metadata.MD) {
	if h.err != nil {
		return
	}
	if len(md) > 0 {
		h.headers += "\n\nTrailers\n" + formatHeaders(md)
	}
	h.emit(event{Type: "status", Status: s.Code().String(), Body: s.Message(), Failed: s.Code() != codes.OK, Headers: strings.TrimSpace(h.headers), Size: h.size})
}
