use crate::ids::ESSENCE_FRACTURE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Essence Fracture: Return two target creatures to their owners' hands.
// Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ESSENCE_FRACTURE, "Essence Fracture", "{3}{U}{U}")
        .spell(
            vec![TargetSpec::creature().exactly(Amount::Fixed(2))],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_ability(Ability::cycling("{2}{U}"))
}
