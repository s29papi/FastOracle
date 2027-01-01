import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import { startSolverWorker } from "./solver-worker.js";

const host = process.env.HOST ?? "0.0.0.0";
const port = Number.parseInt(process.env.PORT ?? "8080", 10);
const worker = startSolverWorker();

function sendJson(response: ServerResponse, status: number, body: unknown): void {
  response.writeHead(status, { "content-type": "application/json; charset=utf-8" });
  response.end(`${JSON.stringify(body)}\n`);
}

function handleRequest(request: IncomingMessage, response: ServerResponse): void {
  const path = new URL(request.url ?? "/", `http://${request.headers.host ?? "localhost"}`).pathname;

  if (request.method === "GET" && path === "/health") {
    sendJson(response, 200, {
      status: "ok",
      service: "fastoracle-solver",
      worker: worker.status(),
    });
    return;
  }

  if (request.method === "GET" && path === "/api/v1") {
    sendJson(response, 200, {
      service: "fastoracle-solver",
      status: "ready",
      endpoints: ["GET /health", "GET /api/v1/solver/status"],
    });
    return;
  }

  if (request.method === "GET" && path === "/api/v1/solver/status") {
    sendJson(response, 200, worker.status());
    return;
  }

  sendJson(response, 404, { error: "not_found" });
}

if (!Number.isInteger(port) || port < 1 || port > 65535) {
  throw new Error(`PORT must be an integer between 1 and 65535; received ${process.env.PORT}`);
}

const server = createServer(handleRequest);

server.listen(port, host, () => {
  console.log(`FastOracle Solver API listening at http://${host}:${port}`);
});

function shutdown(signal: NodeJS.Signals): void {
  console.log(`Received ${signal}; shutting down.`);
  worker.stop();
  server.close((error) => {
    if (error) {
      console.error("Server shutdown failed:", error);
      process.exitCode = 1;
    }
  });
}

process.on("SIGINT", shutdown);
process.on("SIGTERM", shutdown);
