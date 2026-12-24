use crate::helpers::*;
use crate::ids::FORGEHAMMER_CENTURION;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Forgehammer Centurion: Whenever another creature or artifact you control is put into a graveyard from the battlefield, put an oil counter on this creature.
// Whenever this creature attacks, you may remove two oil counters from it. When you do, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORGEHAMMER_CENTURION,
        "Forgehammer Centurion",
        "{2}{R}",
        &["Phyrexian", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                artifact_or_creature().you_control().other(),
                FilterZone::Battlefield,
            ),
            vec![],
            put_counters(Objects::This, oil(), 1),
        )
        .with_text("Whenever another creature or artifact you control is put into a graveyard from the battlefield, put an oil counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // "You may remove two oil counters": only possible with two.
            Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: oil(),
                            count: Amount::Fixed(2),
                        },
                        // Rule 603.12: "when you do".
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::creature()],
                            effect: Box::new(Effect::restrict(
                                Objects::Target(0),
                                Restriction::CantBlock,
                            )),
                        },
                    ])),
                },
        )
        .with_text("Whenever this creature attacks, you may remove two oil counters from it. When you do, target creature can't block this turn."),
    )
}
