use crate::ids::BANDAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Bandage: Prevent the next 1 damage that would be dealt to any target this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BANDAGE, "Bandage", "{W}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
            Effect::draw(1),
        ]),
    )
}
