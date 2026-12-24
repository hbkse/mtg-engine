use crate::helpers::ice_age::{then_draw_next_upkeep, unless_pays};
use crate::ids::FORCE_VOID;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Force Void: Counter target spell unless its controller pays {1}.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORCE_VOID, "Force Void", "{2}{U}").spell(
        vec![TargetSpec::spell()],
        then_draw_next_upkeep(unless_pays(
            PlayerRef::ControllerOfTarget(0),
            "{1}",
            Effect::counter(0),
        )),
    )
}
