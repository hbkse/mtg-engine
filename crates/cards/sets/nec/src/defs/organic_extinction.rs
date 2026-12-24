use crate::ids::ORGANIC_EXTINCTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Organic Extinction: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Destroy all nonartifact creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ORGANIC_EXTINCTION, "Organic Extinction", "{8}{W}{W}")
        .with_ability(Ability::improvise())
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().not_type(CardType::Artifact),
            )),
        )
}
