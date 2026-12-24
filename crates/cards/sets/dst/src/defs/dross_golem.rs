use crate::ids::DROSS_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Dross Golem: Affinity for Swamps (This spell costs {1} less to cast for each Swamp you control.)
// Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DROSS_GOLEM, "Dross Golem", "{5}", &["Golem"], 3, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Fear])
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Swamp"),
        ))
}
