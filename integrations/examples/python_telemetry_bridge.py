"""Example Veyra local telemetry integration bridge."""
import json
import socket

def send_state(player_state: str, speed_kmh: float = 0.0, gear: int = 1, rpm: int = 1200) -> None:
    payload = {
        "application": "example_sim",
        "player_state": player_state,
        "vehicle": {
            "type": "car" if player_state == "driving" else "none",
            "speed": speed_kmh,
            "gear": gear,
            "rpm": rpm,
        },
    }
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    sock.sendto(json.dumps(payload).encode("utf-8"), ("127.0.0.1", 48152))

if __name__ == "__main__":
    send_state("driving", speed_kmh=118.4, gear=4, rpm=4600)
    print("Sent telemetry event to Veyra integration port 48152.")
