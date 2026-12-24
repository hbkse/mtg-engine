use crate::ids::TANGLE_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Tangle Golem: Affinity for Forests (This spell costs {1} less to cast for each Forest you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TANGLE_GOLEM, "Tangle Golem", "{7}", &["Golem"], 5, 4)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Forest"),
        ))
}
