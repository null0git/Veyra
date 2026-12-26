# Veyra Integration SDK

Send UTF-8 JSON telemetry events to `127.0.0.1:48152` (UDP) to drive live Android companion gauges and automatic mode switching:

```json
{
  "application": "gta_v",
  "player_state": "driving",
  "vehicle": { "type": "car", "speed_kmh": 112, "gear": 4, "rpm": 4300 }
}
```

Supported `player_state` values: `walking`, `driving`, `flying`, `aircraft`, `horse`, `truck`, `spacecraft`.
