use crate::helpers::*;
use crate::ids::TOSKI_BEARER_OF_SECRETS;
use mtg_engine_core::ability::{
    Ability, DamageRecipient, Keyword::Indestructible, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Toski, Bearer of Secrets: This spell can't be countered.
// Indestructible
// Toski attacks each combat if able.
// Whenever a creature you control deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOSKI_BEARER_OF_SECRETS,
        "Toski, Bearer of Secrets",
        "{3}{G}",
        &["Squirrel"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Indestructible])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control deals combat damage to a player, draw a card."),
    )
}
