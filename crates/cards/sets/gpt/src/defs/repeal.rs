use crate::helpers::*;
use crate::ids::REPEAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Repeal: Return target nonland permanent with mana value X to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REPEAL, "Repeal", "{X}{U}").spell(
        vec![TargetSpec::object(
            nonland_permanent().mana_value_amount(Amount::X),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::draw(1),
        ]),
    )
}
