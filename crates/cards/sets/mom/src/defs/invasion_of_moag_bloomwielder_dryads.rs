use crate::helpers::*;
use crate::ids::INVASION_OF_MOAG_BLOOMWIELDER_DRYADS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Invasion of Moag: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, put a +1/+1 counter on each creature you control.
// // Bloomwielder Dryads: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// At the beginning of your end step, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_MOAG_BLOOMWIELDER_DRYADS,
        "Invasion of Moag",
        "{2}{G}{W}",
        &["Siege"],
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::PutCounters {
            on: Objects::Matching(creatures_you_control()),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        })
        .with_text("When this Siege enters, put a +1/+1 counter on each creature you control."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_MOAG_BLOOMWIELDER_DRYADS,
            "Bloomwielder Dryads",
            "",
            &["Dryad"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Green, Color::White])
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::creature().you_control()],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text("At the beginning of your end step, put a +1/+1 counter on target creature you control."),
        ),
    )
}
