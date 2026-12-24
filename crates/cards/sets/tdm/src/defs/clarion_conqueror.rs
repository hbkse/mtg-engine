use crate::ids::CLARION_CONQUEROR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Clarion Conqueror: Flying
// Activated abilities of artifacts, creatures, and planeswalkers can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLARION_CONQUEROR,
        "Clarion Conqueror",
        "{2}{W}",
        &["Dragon"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 602.5: mana abilities are activated abilities too.
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Creature,
            CardType::Planeswalker,
        ]),
    )))
}
