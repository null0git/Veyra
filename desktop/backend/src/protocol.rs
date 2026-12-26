use thiserror::Error;

pub const PROTOCOL_VERSION: u8 = 1;
pub const MAGIC_BYTES: [u8; 2] = [0x56, 0x59];
pub const DISCOVERY_QUERY: &[u8] = b"VEYRA_DISCOVER";
pub const PACKET_SIZE_BYTES: usize = 48;
pub const HEARTBEAT_SIZE_BYTES: usize = 16;
pub const RUMBLE_SIZE_BYTES: usize = 16;

pub const PKT_INPUT_STATE: u8 = 0x01;
pub const PKT_HEARTBEAT: u8 = 0x02;
pub const PKT_RUMBLE_FEEDBACK: u8 = 0x10;

pub mod buttons {
    pub const DPAD_UP: u32 = 1 << 0;
    pub const DPAD_DOWN: u32 = 1 << 1;
    pub const DPAD_LEFT: u32 = 1 << 2;
    pub const DPAD_RIGHT: u32 = 1 << 3;
    pub const START: u32 = 1 << 4;
    pub const BACK: u32 = 1 << 5;
    pub const LEFT_THUMB: u32 = 1 << 6;
    pub const RIGHT_THUMB: u32 = 1 << 7;
    pub const LEFT_SHOULDER: u32 = 1 << 8;
    pub const RIGHT_SHOULDER: u32 = 1 << 9;
    pub const GUIDE: u32 = 1 << 10;
    pub const SOUTH_A: u32 = 1 << 12;
    pub const EAST_B: u32 = 1 << 13;
    pub const WEST_X: u32 = 1 << 14;
    pub const NORTH_Y: u32 = 1 << 15;
}

pub fn mode_name_from_id(mode_id: u16) -> &'static str {
    match mode_id {
        1 => "racing_wheel",
        2 => "aircraft_cockpit",
        3 => "horse_riding",
        4 => "truck_sim",
        5 => "space_panel",
        6 => "custom",
        _ => "gamepad",
    }
}

pub fn mode_id_from_name(name: &str) -> u16 {
    match name {
        "racing_wheel" => 1,
        "aircraft_cockpit" => 2,
        "horse_riding" => 3,
        "truck_sim" => 4,
        "space_panel" => 5,
        "custom" => 6,
        _ => 0,
    }
}

#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("packet too short: expected {expected} bytes, got {actual}")]
    TooShort { expected: usize, actual: usize },
    #[error("invalid magic bytes")]
    InvalidMagic,
    #[error("unsupported protocol version: {0}")]
    UnsupportedVersion(u8),
    #[error("unexpected packet type: {0}")]
    InvalidPacketType(u8),
    #[error("checksum mismatch")]
    ChecksumMismatch,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InputPacket {
    pub session_token: u32,
    pub player_slot: u8,
    pub has_imu: bool,
    pub mode_id: u16,
    pub sequence: u32,
    pub timestamp_ms: u32,
    pub buttons: u32,
    pub left_stick_x: i16,
    pub left_stick_y: i16,
    pub right_stick_x: i16,
    pub right_stick_y: i16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub gyro_x: i16,
    pub gyro_y: i16,
    pub gyro_z: i16,
    pub accel_x: i16,
    pub accel_y: i16,
}

impl InputPacket {
    pub fn encode(&self) -> [u8; PACKET_SIZE_BYTES] {
        let mut buf = [0u8; PACKET_SIZE_BYTES];
        buf[0..2].copy_from_slice(&MAGIC_BYTES);
        buf[2] = PROTOCOL_VERSION;
        buf[3] = PKT_INPUT_STATE;
        buf[4..8].copy_from_slice(&self.session_token.to_le_bytes());
        buf[8] = self.player_slot;
        buf[9] = u8::from(self.has_imu);
        buf[10..12].copy_from_slice(&self.mode_id.to_le_bytes());
        buf[12..16].copy_from_slice(&self.sequence.to_le_bytes());
        buf[16..20].copy_from_slice(&self.timestamp_ms.to_le_bytes());
        buf[20..24].copy_from_slice(&self.buttons.to_le_bytes());
        buf[24..26].copy_from_slice(&self.left_stick_x.to_le_bytes());
        buf[26..28].copy_from_slice(&self.left_stick_y.to_le_bytes());
        buf[28..30].copy_from_slice(&self.right_stick_x.to_le_bytes());
        buf[30..32].copy_from_slice(&self.right_stick_y.to_le_bytes());
        buf[32] = self.left_trigger;
        buf[33] = self.right_trigger;
        buf[34..36].copy_from_slice(&self.gyro_x.to_le_bytes());
        buf[36..38].copy_from_slice(&self.gyro_y.to_le_bytes());
        buf[38..40].copy_from_slice(&self.gyro_z.to_le_bytes());
        buf[40..42].copy_from_slice(&self.accel_x.to_le_bytes());
        buf[42..44].copy_from_slice(&self.accel_y.to_le_bytes());
        let sum = fnv1a_32(&buf[0..44]);
        buf[44..48].copy_from_slice(&sum.to_le_bytes());
        buf
    }

    pub fn decode(buf: &[u8]) -> Result<Self, ProtocolError> {
        if buf.len() < PACKET_SIZE_BYTES {
            return Err(ProtocolError::TooShort {
                expected: PACKET_SIZE_BYTES,
                actual: buf.len(),
            });
        }
        if buf[0..2] != MAGIC_BYTES {
            return Err(ProtocolError::InvalidMagic);
        }
        if buf[2] != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(buf[2]));
        }
        if buf[3] != PKT_INPUT_STATE {
            return Err(ProtocolError::InvalidPacketType(buf[3]));
        }
        let expected = u32::from_le_bytes(buf[44..48].try_into().unwrap());
        let actual = fnv1a_32(&buf[0..44]);
        if expected != actual {
            return Err(ProtocolError::ChecksumMismatch);
        }
        Ok(Self {
            session_token: u32::from_le_bytes(buf[4..8].try_into().unwrap()),
            player_slot: buf[8],
            has_imu: (buf[9] & 1) == 1,
            mode_id: u16::from_le_bytes(buf[10..12].try_into().unwrap()),
            sequence: u32::from_le_bytes(buf[12..16].try_into().unwrap()),
            timestamp_ms: u32::from_le_bytes(buf[16..20].try_into().unwrap()),
            buttons: u32::from_le_bytes(buf[20..24].try_into().unwrap()),
            left_stick_x: i16::from_le_bytes(buf[24..26].try_into().unwrap()),
            left_stick_y: i16::from_le_bytes(buf[26..28].try_into().unwrap()),
            right_stick_x: i16::from_le_bytes(buf[28..30].try_into().unwrap()),
            right_stick_y: i16::from_le_bytes(buf[30..32].try_into().unwrap()),
            left_trigger: buf[32],
            right_trigger: buf[33],
            gyro_x: i16::from_le_bytes(buf[34..36].try_into().unwrap()),
            gyro_y: i16::from_le_bytes(buf[36..38].try_into().unwrap()),
            gyro_z: i16::from_le_bytes(buf[38..40].try_into().unwrap()),
            accel_x: i16::from_le_bytes(buf[40..42].try_into().unwrap()),
            accel_y: i16::from_le_bytes(buf[42..44].try_into().unwrap()),
        })
    }

    pub fn neutral(player_slot: u8) -> Self {
        Self {
            player_slot,
            ..Self::default()
        }
    }
}

/// 16-byte heartbeat packet. On server echo, bytes 5..7 carry active mode_id & theme_id
/// so PC profile/game auto-switching immediately updates the Android phone UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeartbeatPacket {
    pub player_slot: u8,
    pub target_mode_id: u8,
    pub target_theme_id: u8,
    pub flags: u8,
    pub client_timestamp_ms: u32,
}

impl HeartbeatPacket {
    pub fn encode(&self) -> [u8; HEARTBEAT_SIZE_BYTES] {
        let mut buf = [0u8; HEARTBEAT_SIZE_BYTES];
        buf[0..2].copy_from_slice(&MAGIC_BYTES);
        buf[2] = PROTOCOL_VERSION;
        buf[3] = PKT_HEARTBEAT;
        buf[4] = self.player_slot;
        buf[5] = self.target_mode_id;
        buf[6] = self.target_theme_id;
        buf[7] = self.flags;
        buf[8..12].copy_from_slice(&self.client_timestamp_ms.to_le_bytes());
        let sum = fnv1a_32(&buf[0..12]);
        buf[12..16].copy_from_slice(&sum.to_le_bytes());
        buf
    }

    pub fn decode(buf: &[u8]) -> Result<Self, ProtocolError> {
        if buf.len() < HEARTBEAT_SIZE_BYTES {
            return Err(ProtocolError::TooShort {
                expected: HEARTBEAT_SIZE_BYTES,
                actual: buf.len(),
            });
        }
        if buf[0..2] != MAGIC_BYTES {
            return Err(ProtocolError::InvalidMagic);
        }
        if buf[2] != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(buf[2]));
        }
        if buf[3] != PKT_HEARTBEAT {
            return Err(ProtocolError::InvalidPacketType(buf[3]));
        }
        let expected = u32::from_le_bytes(buf[12..16].try_into().unwrap());
        let actual = fnv1a_32(&buf[0..12]);
        if expected != actual {
            return Err(ProtocolError::ChecksumMismatch);
        }
        Ok(Self {
            player_slot: buf[4],
            target_mode_id: buf[5],
            target_theme_id: buf[6],
            flags: buf[7],
            client_timestamp_ms: u32::from_le_bytes(buf[8..12].try_into().unwrap()),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RumblePacket {
    pub player_slot: u8,
    pub strong_motor: u8,
    pub weak_motor: u8,
    pub duration_ms: u16,
}

impl RumblePacket {
    pub fn encode(&self) -> [u8; RUMBLE_SIZE_BYTES] {
        let mut buf = [0u8; RUMBLE_SIZE_BYTES];
        buf[0..2].copy_from_slice(&MAGIC_BYTES);
        buf[2] = PROTOCOL_VERSION;
        buf[3] = PKT_RUMBLE_FEEDBACK;
        buf[4] = self.player_slot;
        buf[5] = self.strong_motor;
        buf[6] = self.weak_motor;
        buf[8..10].copy_from_slice(&self.duration_ms.to_le_bytes());
        let sum = fnv1a_32(&buf[0..12]);
        buf[12..16].copy_from_slice(&sum.to_le_bytes());
        buf
    }

    pub fn decode(buf: &[u8]) -> Result<Self, ProtocolError> {
        if buf.len() < RUMBLE_SIZE_BYTES {
            return Err(ProtocolError::TooShort {
                expected: RUMBLE_SIZE_BYTES,
                actual: buf.len(),
            });
        }
        if buf[0..2] != MAGIC_BYTES {
            return Err(ProtocolError::InvalidMagic);
        }
        if buf[2] != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(buf[2]));
        }
        if buf[3] != PKT_RUMBLE_FEEDBACK {
            return Err(ProtocolError::InvalidPacketType(buf[3]));
        }
        let expected = u32::from_le_bytes(buf[12..16].try_into().unwrap());
        let actual = fnv1a_32(&buf[0..12]);
        if expected != actual {
            return Err(ProtocolError::ChecksumMismatch);
        }
        Ok(Self {
            player_slot: buf[4],
            strong_motor: buf[5],
            weak_motor: buf[6],
            duration_ms: u16::from_le_bytes(buf[8..10].try_into().unwrap()),
        })
    }
}

pub fn fnv1a_32(data: &[u8]) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in data {
        hash ^= *byte as u32;
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_input_packet() {
        let packet = InputPacket {
            session_token: 0x1234_ABCD,
            player_slot: 2,
            has_imu: true,
            mode_id: 3,
            sequence: 99,
            timestamp_ms: 42_000,
            buttons: buttons::SOUTH_A | buttons::RIGHT_SHOULDER,
            left_stick_x: -16_000,
            left_stick_y: 22_500,
            right_stick_x: 4_000,
            right_stick_y: -3_200,
            left_trigger: 120,
            right_trigger: 255,
            gyro_x: 15,
            gyro_y: -32,
            gyro_z: 8,
            accel_x: 0,
            accel_y: 980,
        };
        let decoded = InputPacket::decode(&packet.encode()).expect("valid input packet");
        assert_eq!(packet, decoded);
    }

    #[test]
    fn round_trip_rumble_packet() {
        let rumble = RumblePacket {
            player_slot: 1,
            strong_motor: 210,
            weak_motor: 128,
            duration_ms: 450,
        };
        let decoded = RumblePacket::decode(&rumble.encode()).expect("valid rumble packet");
        assert_eq!(rumble, decoded);
    }

    #[test]
    fn round_trip_heartbeat_packet() {
        let hb = HeartbeatPacket {
            player_slot: 3,
            target_mode_id: 2,
            target_theme_id: 1,
            flags: 1,
            client_timestamp_ms: 987_654,
        };
        let decoded = HeartbeatPacket::decode(&hb.encode()).expect("valid heartbeat packet");
        assert_eq!(hb, decoded);
    }
}
