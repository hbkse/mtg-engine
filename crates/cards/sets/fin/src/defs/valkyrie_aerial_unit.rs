use crate::ids::VALKYRIE_AERIAL_UNIT;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Valkyrie Aerial Unit: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Flying
// When this creature enters, surveil 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALKYRIE_AERIAL_UNIT,
        "Valkyrie Aerial Unit",
        "{5}{U}{U}",
        &["Construct"],
        5,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control(),
    ))
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::surveil(2)).with_text("When this creature enters, surveil 2."),
    )
}
