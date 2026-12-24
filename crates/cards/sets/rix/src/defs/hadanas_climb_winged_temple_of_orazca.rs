use crate::helpers::*;
use crate::ids::HADANAS_CLIMB_WINGED_TEMPLE_OF_ORAZCA;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Hadana's Climb: At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. Then if that creature has three or more +1/+1 counters on it, transform Hadana's Climb.
// // Winged Temple of Orazca: (Transforms from Hadana's Climb.)
// {T}: Add one mana of any color.
// {1}{G}{U}, {T}: Target creature you control gains flying and gets +X/+X until end of turn, where X is its power.
pub fn card() -> CardDefinition {
    let power = || Amount::Quantity {
        of: Objects::Target(0),
        what: Quantity::Power,
    };
    CardDefinition::enchantment(
        HADANAS_CLIMB_WINGED_TEMPLE_OF_ORAZCA,
        "Hadana's Climb",
        "{1}{G}{U}",
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Target(0)),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                        },
                        n: 3,
                    },
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. Then if that creature has three or more +1/+1 counters on it, transform Hadana's Climb."),
    )
    .with_back_face(
        CardDefinition::land(
            HADANAS_CLIMB_WINGED_TEMPLE_OF_ORAZCA,
            "Winged Temple of Orazca",
        )
        .legendary()
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}{U}"), Cost::Tap],
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: power(),
                        toughness: power(),
                    },
                    Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                ]),
            )
            .with_text("{1}{G}{U}, {T}: Target creature you control gains flying and gets +X/+X until end of turn, where X is its power."),
        ),
    )
}
