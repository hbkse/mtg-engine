use crate::ids::MA_CHAO_WESTERN_WARRIOR;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ma Chao, Western Warrior: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// Whenever Ma Chao attacks alone, it can't be blocked this combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MA_CHAO_WESTERN_WARRIOR,
        "Ma Chao, Western Warrior",
        "{3}{R}{R}",
        &["Human", "Soldier", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Horsemanship])
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::attached_self()),
            vec![],
            // Rule 511.2.
            Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                Objects::This,
                Restriction::CantBeBlocked,
            ))),
        )
        .with_text("Whenever Ma Chao attacks alone, it can't be blocked this combat."),
    )
}
