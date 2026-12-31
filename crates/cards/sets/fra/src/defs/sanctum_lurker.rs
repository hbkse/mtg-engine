use crate::helpers::*;
use crate::ids::SANCTUM_LURKER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sanctum Lurker: When this creature enters, empower Jace 1. Planeswalkers you control aren't put into their owners' graveyards for having 0 loyalty. Planeswalkers you control have "[+2]: This planeswalker deals 1 damage to each opponent and you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANCTUM_LURKER,
        "Sanctum Lurker",
        "{2}{B}",
        &["Horror"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::empower_jace(1))
            .with_text("When this creature enters, empower Jace 1."),
    )
    // Rule 704.5i.
    .with_ability(Ability::Static(
        StaticAbility::NotPutIntoGraveyardForZeroLoyalty {
            filter: planeswalkers_you_control(),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: planeswalkers_you_control(),
        ability: Box::new(
            Ability::loyalty(2, vec![], ping_each_opponent_and_gain()).with_text(
                "[+2]: This planeswalker deals 1 damage to each opponent and you gain 1 life.",
            ),
        ),
    }))
}
