use crate::helpers::*;
use crate::ids::OMNATH_LOCUS_OF_RAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Omnath, Locus of Rage: Landfall — Whenever a land you control enters, create a 5/5 red and green Elemental creature token.
// Whenever Omnath or another Elemental you control dies, Omnath deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OMNATH_LOCUS_OF_RAGE,
        "Omnath, Locus of Rage",
        "{3}{R}{R}{G}{G}",
        &["Elemental"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::create_tokens(token("bfz", token_ids::ELEMENTAL_5_5_RED_GREEN), 1),
        )
        .with_text("Landfall — Whenever a land you control enters, create a 5/5 red and green Elemental creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(this_or(ObjectFilter::permanent().subtype("Elemental").you_control())),
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
        )
        .with_text("Whenever Omnath or another Elemental you control dies, Omnath deals 3 damage to any target."),
    )
}
