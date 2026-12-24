use crate::helpers::{mana, put_counters};
use crate::ids::VOLRATH_THE_SHAPESTEALER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Volrath, the Shapestealer: At the beginning of combat on your turn, put a -1/-1 counter on up to one target creature.
// {1}: Until your next turn, Volrath becomes a copy of target creature with a counter on it, except it's 7/5 and it has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLRATH_THE_SHAPESTEALER,
        "Volrath, the Shapestealer",
        "{2}{B}{G}{U}",
        &["Phyrexian", "Shapeshifter"],
        7,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().optional()],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("At the beginning of combat on your turn, put a -1/-1 counter on up to one target creature."),
    )
    .with_ability(
        // Rules 707.9a-b: the copy is 7/5 and has this ability.
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_any_counter(),
            )],
            Effect::UntilYourNextTurn(Box::new(Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::Target(0),
                except: CopyExceptions {
                    power_toughness: Some((7, 5)),
                    ..Default::default()
                },
                keep_this_ability: true,
                until_end_of_turn: true,
            })),
        )
        .with_text("{1}: Until your next turn, Volrath becomes a copy of target creature with a counter on it, except it's 7/5 and it has this ability."),
    )
}
