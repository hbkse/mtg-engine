use crate::ids::OXIDDA_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Oxidda Golem: Affinity for Mountains (This spell costs {1} less to cast for each Mountain you control.)
// Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(OXIDDA_GOLEM, "Oxidda Golem", "{6}", &["Golem"], 3, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Haste])
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Mountain"),
        ))
}
