#pragma once

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Compact HID gamepad report submitted to a virtual HID device slot.
 * Aligns with desktop/backend/src/protocol.rs for zero-copy translation.
 */
typedef struct VeyraHidReport {
    uint8_t  report_id;
    uint32_t buttons;
    int16_t  left_stick_x;
    int16_t  left_stick_y;
    int16_t  right_stick_x;
    int16_t  right_stick_y;
    uint8_t  left_trigger;
    uint8_t  right_trigger;
    uint8_t  hat_switch;
} VeyraHidReport;

typedef enum VeyraDriverStatus {
    VEYRA_DRIVER_OK = 0,
    VEYRA_DRIVER_NOT_INSTALLED = 1,
    VEYRA_DRIVER_INVALID_SLOT = 2,
    VEYRA_DRIVER_ERROR = 3
} VeyraDriverStatus;

VeyraDriverStatus veyra_vhf_create_slot(uint8_t player_slot);
VeyraDriverStatus veyra_vhf_submit_report(uint8_t player_slot, const VeyraHidReport* report);
VeyraDriverStatus veyra_vhf_destroy_slot(uint8_t player_slot);

#ifdef __cplusplus
}
#endif
