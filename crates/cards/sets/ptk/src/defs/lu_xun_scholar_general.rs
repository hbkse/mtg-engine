use crate::ids::LU_XUN_SCHOLAR_GENERAL;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Lu Xun, Scholar General: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// Whenever Lu Xun deals damage to an opponent, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LU_XUN_SCHOLAR_GENERAL,
        "Lu Xun, Scholar General",
        "{2}{U}{U}",
        &["Human", "Soldier"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Horsemanship])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever Lu Xun deals damage to an opponent, you may draw a card."),
    )
}
