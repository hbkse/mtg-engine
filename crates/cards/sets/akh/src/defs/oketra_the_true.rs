use crate::helpers::*;
use crate::ids::OKETRA_THE_TRUE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Oketra the True: Double strike, indestructible
// Oketra the True can't attack or block unless you control at least three other creatures.
// {3}{W}: Create a 1/1 white Warrior creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OKETRA_THE_TRUE, "Oketra the True", "{3}{W}", &["God"], 3, 6)
        .legendary()
        .with_keywords(&[Keyword::DoubleStrike, Keyword::Indestructible])
        .with_ability(self_static(
            Condition::Not(Box::new(control_at_least(
                ObjectFilter::creature().you_control().other(),
                3,
            ))),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttackOrBlock,
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{W}")],
                vec![],
                Effect::create_tokens(token("akh", token_ids::WARRIOR_1_1_WHITE_VIGILANCE), 1),
            )
            .with_text("{3}{W}: Create a 1/1 white Warrior creature token with vigilance."),
        )
}
