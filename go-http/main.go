package main

import (
	"context"
	"fmt"
	"log"
	"net/http"
	"os/signal"
	"syscall"

	swiish "github.com/swii-sh/swii.sh-sdk-go"
)

func main() {
	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGINT, syscall.SIGTERM)
	defer stop()

	mux := http.NewServeMux()
	mux.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
		if id, ok := swiish.RequestIdentity(r); ok {
			fmt.Fprintf(w, "Hello %s (%s)!\n", id.Email, id.UserID)
			return
		}
		fmt.Fprintln(w, "Hello from Go over swiish!")
	})

	// Reads SWIISH_GATEWAY, SWIISH_ORG (or SWIISH_NETWORK_ID), SWIISH_AUTH_TOKEN, SWIISH_PORTAL_NAME,
	// and optional SWIISH_DOMAIN (for <name>.<domain>) or SWIISH_PORTAL_TLS_ENABLED / SWIISH_PORTAL_SNI.
	// Serves at https://<name>.<org>.swii.sh (or https://<name>.<domain> when SWIISH_DOMAIN is set).
	log.Fatal(swiish.ListenAndServeHTTP(ctx, swiish.Config{
		Name: "go-demo",
	}, mux))
}
