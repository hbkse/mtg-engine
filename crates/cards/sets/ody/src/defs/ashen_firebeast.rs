use crate::helpers::*;
use crate::ids::ASHEN_FIREBEAST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect};
use mtg_engine_core::target::ObjectFilter;

// Ashen Firebeast: {1}{R}: This creature deals 1 damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHEN_FIREBEAST,
        "Ashen Firebeast",
        "{6}{R}{R}",
        &["Elemental", "Beast"],
        6,
        6,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::damage(
                1,
                DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
            ),
        )
        .with_text("{1}{R}: This creature deals 1 damage to each creature without flying."),
    )
}
