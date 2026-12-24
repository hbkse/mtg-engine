use crate::ids::SYMBOL_OF_UNSUMMONING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Symbol of Unsummoning: Return target creature to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SYMBOL_OF_UNSUMMONING, "Symbol of Unsummoning", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::draw(1),
        ]),
    )
}
