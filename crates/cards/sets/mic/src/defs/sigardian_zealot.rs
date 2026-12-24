use crate::ids::SIGARDIAN_ZEALOT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, Together};
use mtg_engine_core::turn::Step;

// Sigardian Zealot: At the beginning of combat on your turn, choose any number of creatures with different powers. Each of them gets +X/+X and gains vigilance until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGARDIAN_ZEALOT,
        "Sigardian Zealot",
        "{4}{G}",
        &["Human", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![Together::DifferentPowers],
                }
                .named("chosen"),
                Effect::Pump {
                    what: Objects::named("chosen"),
                    power: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                    toughness: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
                Effect::gain_keyword(Objects::named("chosen"), Keyword::Vigilance),
            ]),
        )
        .with_text("At the beginning of combat on your turn, choose any number of creatures with different powers. Each of them gets +X/+X and gains vigilance until end of turn, where X is this creature's power."),
    )
}
