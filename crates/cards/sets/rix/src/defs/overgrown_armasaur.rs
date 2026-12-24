use crate::helpers::*;
use crate::ids::OVERGROWN_ARMASAUR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Overgrown Armasaur: Enrage — Whenever this creature is dealt damage, create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERGROWN_ARMASAUR,
        "Overgrown Armasaur",
        "{3}{G}{G}",
        &["Dinosaur"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::create_tokens(token("rix", token_ids::SAPROLING), 1),
        )
        .with_text("Enrage — Whenever this creature is dealt damage, create a 1/1 green Saproling creature token."),
    )
}
