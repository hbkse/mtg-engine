use crate::helpers::*;
use crate::ids::JON_IRENICUS_SHATTERED_ONE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Jon Irenicus, Shattered One: At the beginning of your end step, target opponent gains control of up to one target creature you control. Put two +1/+1 counters on it and tap it. It's goaded for the rest of the game and it gains "This creature can't be sacrificed." (It attacks each combat if able and attacks a player other than you if able.)
// Whenever a creature you own but don't control attacks, you draw a card.
pub fn card() -> CardDefinition {
    let cant_be_sacrificed = Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeSacrificed,
    });
    CardDefinition::creature(JON_IRENICUS_SHATTERED_ONE, "Jon Irenicus, Shattered One", "{2}{U}{B}", &["Elf", "Wizard"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![
                    TargetSpec::opponent(),
                    TargetSpec::object(creatures_you_control()).optional(),
                ],
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(1),
                        player: PlayerRef::Target(0),
                        until_end_of_turn: false,
                    },
                    put_counters(Objects::Target(1), CounterKind::PlusOnePlusOne, 2),
                    Effect::Tap(Objects::Target(1)),
                    Effect::goaded_for(Objects::Target(1), Effect::for_the_rest_of_the_game),
                    Effect::Continuous {
                        what: Objects::Target(1),
                        kind: ContinuousEffectKind::GainAbility(Box::new(cant_be_sacrificed)),
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("At the beginning of your end step, target opponent gains control of up to one target creature you control. Put two +1/+1 counters on it and tap it. It's goaded for the rest of the game and it gains \"This creature can't be sacrificed.\""),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attacks(
                    ObjectFilter::creature()
                        .you_own()
                        .with(!Predicate::Controller(ControllerFilter::You)),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a creature you own but don't control attacks, you draw a card."),
        )
}
