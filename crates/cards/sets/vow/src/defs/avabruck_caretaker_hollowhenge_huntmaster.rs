use crate::helpers::*;
use crate::ids::AVABRUCK_CARETAKER_HOLLOWHENGE_HUNTMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Avabruck Caretaker: Hexproof
// At the beginning of combat on your turn, put two +1/+1 counters on another target creature you control.
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Hollowhenge Huntmaster: Hexproof
// Other permanents you control have hexproof.
// At the beginning of combat on your turn, put two +1/+1 counters on each creature you control.
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVABRUCK_CARETAKER_HOLLOWHENGE_HUNTMASTER,
        "Avabruck Caretaker",
        "{4}{G}{G}",
        &["Human", "Werewolf"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control().other())],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
        )
        .with_text("At the beginning of combat on your turn, put two +1/+1 counters on another target creature you control."),
    )
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            AVABRUCK_CARETAKER_HOLLOWHENGE_HUNTMASTER,
            "Hollowhenge Huntmaster",
            "",
            &["Werewolf"],
            6,
            6,
        )
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Keyword::Hexproof])
        .with_ability(Ability::grant(
            ObjectFilter::permanent().you_control().other(),
            Keyword::Hexproof,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(creatures_you_control()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                },
            )
            .with_text("At the beginning of combat on your turn, put two +1/+1 counters on each creature you control."),
        )
        .with_ability(Ability::nightbound()),
    )
}
