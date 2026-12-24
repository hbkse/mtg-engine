use crate::ids::SPIRE_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Spire Golem: Affinity for Islands (This spell costs {1} less to cast for each Island you control.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIRE_GOLEM, "Spire Golem", "{6}", &["Golem"], 2, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Island"),
        ))
}
