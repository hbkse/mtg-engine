use crate::helpers::ice_age::{draw_next_upkeep, may_draw_up_to};
use crate::ids::ARCANE_DENIAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Arcane Denial: Counter target spell. Its controller may draw up to two cards at the beginning of the next turn's upkeep.
// You draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARCANE_DENIAL, "Arcane Denial", "{1}{U}").spell(
        // Rule 608.2d: how many is chosen as the delayed ability resolves.
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::delayed(
                DelayedAt::NextUpkeep,
                may_draw_up_to(PlayerRef::ControllerOfTarget(0), 2),
            ),
            draw_next_upkeep(),
        ]),
    )
}
