use crate::helpers::*;
use crate::ids::WITHERED_WRETCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Withered Wretch: {1}: Exile target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WITHERED_WRETCH,
        "Withered Wretch",
        "{B}{B}",
        &["Zombie", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("{1}: Exile target card from a graveyard."),
    )
}
