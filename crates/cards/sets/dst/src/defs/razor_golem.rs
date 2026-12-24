use crate::ids::RAZOR_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Razor Golem: Affinity for Plains (This spell costs {1} less to cast for each Plains you control.)
// Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAZOR_GOLEM, "Razor Golem", "{6}", &["Golem"], 3, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Plains"),
        ))
}
