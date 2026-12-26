use crate::protocol::InputPacket;
use crate::virtual_controller::{ControllerProfileKind, DriverError, MockVirtualBackend, VirtualControllerBackend};
use std::sync::Arc;

#[cfg(target_os = "windows")]
mod win_vigem {
    use super::*;
    use std::collections::HashMap;
    use std::sync::mpsc::{self, Sender};
    use tracing::{info, warn};

    enum VigemCmd {
        Attach { slot: u8 },
        Detach { slot: u8 },
        Submit { slot: u8, packet: InputPacket },
    }

    pub struct VigemXInputBackend {
        tx: Sender<VigemCmd>,
        fallback: MockVirtualBackend,
    }

    impl VigemXInputBackend {
        pub fn try_connect() -> Result<Self, String> {
            let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
            let (tx, rx) = mpsc::channel::<VigemCmd>();

            std::thread::Builder::new()
                .name("veyra-vigem-thread".to_string())
                .spawn(move || {
                    let client = match vigem_client::Client::connect() {
                        Ok(c) => Arc::new(c),
                        Err(err) => {
                            let _ = ready_tx.send(Err(format!("ViGEmBus unavailable: {err:?}")));
                            return;
                        }
                    };
                    let _ = ready_tx.send(Ok(()));

                    let mut targets: HashMap<u8, vigem_client::Xbox360Wired<Arc<vigem_client::Client>>> =
                        HashMap::new();

                    while let Ok(cmd) = rx.recv() {
                        match cmd {
                            VigemCmd::Attach { slot } => {
                                if slot > 4 {
                                    warn!("Slot P{slot} exceeds 4-slot Xbox 360 XInput limit.");
                                    continue;
                                }
                                let mut target = vigem_client::Xbox360Wired::new(
                                    client.clone(),
                                    vigem_client::TargetId::XBOX360_WIRED,
                                );
                                match target.plugin().and_then(|_| target.wait_ready()) {
                                    Ok(()) => {
                                        info!("ViGEmBus plugged in REAL Xbox 360 controller for P{slot}");
                                        targets.insert(slot, target);
                                    }
                                    Err(err) => {
                                        warn!("Failed to plug virtual Xbox 360 controller for P{slot}: {err:?}");
                                    }
                                }
                            }
                            VigemCmd::Detach { slot } => {
                                if targets.remove(&slot).is_some() {
                                    info!("ViGEmBus unplugged Xbox 360 controller for P{slot}");
                                }
                            }
                            VigemCmd::Submit { slot, packet } => {
                                if let Some(target) = targets.get_mut(&slot) {
                                    let mut gp = vigem_client::XGamepad::default();
                                    // Safety: XButtons in vigem-client 0.1 is a transparent 2-byte u16 XInput mask.
                                    let raw_buttons = (packet.buttons & 0xFFFF) as u16;
                                    if std::mem::size_of_val(&gp.buttons) == std::mem::size_of::<u16>() {
                                        unsafe {
                                            let ptr = (&mut gp.buttons as *mut _) as *mut u16;
                                            *ptr = raw_buttons;
                                        }
                                    }
                                    gp.left_trigger = packet.left_trigger;
                                    gp.right_trigger = packet.right_trigger;
                                    gp.thumb_lx = packet.left_stick_x;
                                    gp.thumb_ly = packet.left_stick_y;
                                    gp.thumb_rx = packet.right_stick_x;
                                    gp.thumb_ry = packet.right_stick_y;
                                    let _ = target.update(&gp);
                                }
                            }
                        }
                    }
                })
                .map_err(|e| e.to_string())?;

            match ready_rx.recv() {
                Ok(Ok(())) => Ok(Self {
                    tx,
                    fallback: MockVirtualBackend::default(),
                }),
                Ok(Err(msg)) => Err(msg),
                Err(_) => Err("ViGEmBus worker thread exited unexpectedly".to_string()),
            }
        }
    }

    impl VirtualControllerBackend for VigemXInputBackend {
        fn backend_name(&self) -> &'static str {
            "veyra-vigem-xinput"
        }

        fn attach_slot(&self, slot: u8, kind: ControllerProfileKind) -> Result<(), DriverError> {
            let _ = self.fallback.attach_slot(slot, kind);
            let _ = self.tx.send(VigemCmd::Attach { slot });
            Ok(())
        }

        fn detach_slot(&self, slot: u8) -> Result<(), DriverError> {
            let _ = self.fallback.detach_slot(slot);
            let _ = self.tx.send(VigemCmd::Detach { slot });
            Ok(())
        }

        fn submit_state(&self, slot: u8, state: &InputPacket) -> Result<(), DriverError> {
            let _ = self.fallback.submit_state(slot, state);
            let _ = self.tx.send(VigemCmd::Submit {
                slot,
                packet: *state,
            });
            Ok(())
        }
    }
}

/// Connects to the real Windows ViGEmBus kernel driver for XInput emulation when available,
/// otherwise falls back cleanly to the software bridge with an explanatory status note.
pub fn create_default_backend() -> (Arc<dyn VirtualControllerBackend>, String) {
    #[cfg(target_os = "windows")]
    {
        match win_vigem::VigemXInputBackend::try_connect() {
            Ok(vigem) => {
                return (
                    Arc::new(vigem),
                    "ViGEmBus connected — real Xbox 360 XInput active for slots 1-4.".to_string(),
                );
            }
            Err(reason) => {
                return (
                    Arc::new(MockVirtualBackend::default()),
                    format!("{reason}. Install ViGEmBus on Windows to inject XInput into PC games."),
                );
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        (
            Arc::new(MockVirtualBackend::default()),
            "Non-Windows host — using software bridge for protocol testing.".to_string(),
        )
    }
}
