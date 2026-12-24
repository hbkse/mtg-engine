//! Builders for the Commander sets' shared wordings.

use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

/// "If you control your commander" (lieutenant, 207.2c). Rule 903.3: your
/// commander is your deck's, so one you own; outside a Commander game there
/// is none.
pub fn you_control_your_commander() -> Condition {
    crate::one_exists(
        ObjectFilter::permanent()
            .commander()
            .owned_by(ControllerFilter::You)
            .you_control(),
    )
}
