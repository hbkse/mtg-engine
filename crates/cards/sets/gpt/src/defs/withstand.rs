use crate::ids::WITHSTAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Withstand: Prevent the next 3 damage that would be dealt to any target this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WITHSTAND, "Withstand", "{2}{W}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(3)),
            Effect::draw(1),
        ]),
    )
}
