use crate::ids::REBUILD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rebuild: Return all artifacts to their owners' hands.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(REBUILD, "Rebuild", "{2}{U}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![],
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )),
        )
}
