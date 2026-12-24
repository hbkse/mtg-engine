use crate::helpers::*;
use crate::ids::SWORDSMAN_SHARP_SCOUNDREL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Swordsman, Sharp Scoundrel: Whenever another Villain you control enters, attach up to one target Equipment you control to target creature you control.
// Whenever an equipped creature you control attacks, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWORDSMAN_SHARP_SCOUNDREL,
        "Swordsman, Sharp Scoundrel",
        "{1}{B}",
        &["Human", "Hero", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Villain")
                    .you_control()
                    .other(),
            ),
            vec![
                TargetSpec::object(ObjectFilter::permanent().subtype("Equipment").you_control())
                    .optional(),
                TargetSpec::creature().you_control().separate_word(),
            ],
            // Rule 701.3a: attach the Equipment to the creature.
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::Target(1),
            },
        )
        .with_text("Whenever another Villain you control enters, attach up to one target Equipment you control to target creature you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().equipped(true)),
            vec![],
            Effect::connive_objects(Objects::Triggering),
        )
        .with_text("Whenever an equipped creature you control attacks, it connives."),
    )
}
