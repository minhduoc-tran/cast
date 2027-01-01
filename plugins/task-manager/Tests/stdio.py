"""Concurrent stdio clients use the same disposable data directory."""
from concurrent.futures import ThreadPoolExecutor
import json
import subprocess
import sys


def send(proc, message):
    proc.stdin.write(json.dumps(dict(message, jsonrpc="2.0")) + "\n")
    proc.stdin.flush()


def rpc(proc, method, **params):
    send(proc, dict(id=7, method=method, params=params))
    response = json.loads(proc.stdout.readline())
    assert response["id"] == 7 and response["jsonrpc"] == "2.0"
    result = response["result"]
    assert not result.get("isError"), result
    if "content" in result:
        return json.loads(result["content"][0]["text"])
    return result


def run(client):
    with subprocess.Popen([*sys.argv[1:], "--mcp"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, text=True) as p:
        init = rpc(p, "initialize", protocolVersion="2025-06-18", capabilities={},
                   clientInfo={"name": "test", "version": "1"})
        assert init["protocolVersion"] == "2025-06-18"
        send(p, dict(method="notifications/initialized"))
        assert len(rpc(p, "tools/list")["tools"]) == 13
        assert len(rpc(p, "tools/call", name="list_statuses", arguments={})) == 4
        project = rpc(p, "tools/call", name="list_projects", arguments={})[0]["id"]
        if client is None:
            return rpc(p, "tools/call", name="list_tasks", arguments={"limit": 200})
        for n in range(10):
            args = {"title": f"Công việc {client}.{n}", "project": project}
            rpc(p, "tools/call", name="create_task", arguments=args)


with ThreadPoolExecutor(max_workers=4) as pool:
    list(pool.map(run, range(4)))
tasks = run(None)
assert tasks["total"] == len({t["number"] for t in tasks["tasks"]}) == 40
print("40 simultaneous writes from 4 MCP clients persisted")
