use crate::helpers::*;
use crate::ids::NIV_MIZZET_PARUN;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Niv-Mizzet, Parun: This spell can't be countered.
// Flying
// Whenever you draw a card, Niv-Mizzet deals 1 damage to any target.
// Whenever a player casts an instant or sorcery spell, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIV_MIZZET_PARUN,
        "Niv-Mizzet, Parun",
        "{U}{U}{U}{R}{R}{R}",
        &["Dragon", "Wizard"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever you draw a card, Niv-Mizzet deals 1 damage to any target."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, instant_or_sorcery_spell()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a player casts an instant or sorcery spell, you draw a card."),
    )
}
