use crate::helpers::*;
use crate::ids::SECURE_DETENTION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Secure Detention: Enchant artifact or creature
// When this Aura enters, create a 1/1 white Soldier creature token.
// Enchanted permanent can't attack or block, and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SECURE_DETENTION,
        "Secure Detention",
        "{3}{W}",
        artifact_or_creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("msc", token_ids::SOLDIER_1_1_WHITE),
            1,
        ))
        .with_text("When this Aura enters, create a 1/1 white Soldier creature token."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    // Rules 602.5 / 101.2: mana abilities included.
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::attached(),
    )))
}
