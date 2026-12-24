use crate::ids::HEAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Heal: Prevent the next 1 damage that would be dealt to any target this turn.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEAL, "Heal", "{W}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            // Rule 615.7: a shield for the next 1 damage.
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
            // Rule 603.7a: a delayed triggered ability.
            Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1)),
        ]),
    )
}
