use crate::helpers::*;
use crate::ids::CALAMITOUS_TIDE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Calamitous Tide: Return up to two target creatures to their owners' hands. Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALAMITOUS_TIDE, "Calamitous Tide", "{4}{U}{U}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::draw(2),
            discard(1),
        ]),
    )
}
