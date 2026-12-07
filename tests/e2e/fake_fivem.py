"""A tiny fake FiveM server for the end-to-end test: answers dynamic.json,
info.json and players.json like a real FXServer does."""
import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def start(port, name, players, max_players, pure=0):
    body = {
        "/dynamic.json": {"clients": len(players), "gametype": "Roleplay", "hostname": f"^2{name} ^7| test", "mapname": "Los Santos", "sv_maxclients": str(max_players)},
        "/info.json": {"vars": {"sv_projectName": f"^4{name}", "sv_projectDesc": "Fake server for tests", "sv_enforceGameBuild": "3258", "sv_pureLevel": str(pure)}, "resources": ["a", "b"]},
        "/players.json": [{"name": p, "id": i + 1, "ping": 20 + i} for i, p in enumerate(players)],
    }

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):  # noqa: N802
            data = body.get(self.path)
            if data is None:
                self.send_response(404)
                self.end_headers()
                return
            raw = json.dumps(data).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def log_message(self, *_):
            pass

    server = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server
