use crate::helpers::*;
use crate::ids::STARLIGHT_SPECTACULAR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Starlight Spectacular: Parade! — At the beginning of combat on your turn, choose creatures you control one at a time until each creature you control has been chosen. Each of those creatures gets +1/+1 until end of turn for each creature chosen before it. (Places everyone! The first creature in line gets +0/+0.)
pub fn card() -> CardDefinition {
    // Creatures not chosen yet, one at a time until there are none.
    let left = || creatures_you_control().other_than(Objects::named("line"));
    let choose = Effect::choose_objects(PlayerRef::Controller, left(), 1).joining("line");
    let before = || Amount::named("before");
    CardDefinition::enchantment(STARLIGHT_SPECTACULAR, "Starlight Spectacular", "{2}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::when(
                    one_exists(creatures_you_control()),
                    Effect::RepeatWhile {
                        effect: Box::new(choose),
                        condition: one_exists(left()),
                    },
                ),
                Effect::call_amount("before", Amount::Fixed(0)),
                Effect::ForEachObject {
                    what: Objects::named("line"),
                    effect: Box::new(Effect::seq(vec![
                        Effect::Pump {
                            what: Objects::Affected,
                            power: before(),
                            toughness: before(),
                        },
                        Effect::call_amount(
                            "before",
                            Amount::Minus(Box::new(before()), Box::new(Amount::Fixed(-1))),
                        ),
                    ])),
                },
            ]),
        )
        .with_text("Parade! — At the beginning of combat on your turn, choose creatures you control one at a time until each creature you control has been chosen. Each of those creatures gets +1/+1 until end of turn for each creature chosen before it. (Places everyone! The first creature in line gets +0/+0.)"),
    )
}
