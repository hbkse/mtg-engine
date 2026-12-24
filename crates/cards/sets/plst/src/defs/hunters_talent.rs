use crate::helpers::*;
use crate::ids::HUNTERS_TALENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Hunter's Talent: (Gain the next level as a sorcery to add its ability.)
// When this Class enters, target creature you control deals damage equal to its power to target creature you don't control.
// {1}{G}: Level 2
// Whenever you attack, target attacking creature gets +1/+0 and gains trample until end of turn.
// {3}{G}: Level 3
// At the beginning of your end step, if you control a creature with power 4 or greater, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::class(HUNTERS_TALENT, "Hunter's Talent", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::object(creatures_you_control()),
                    TargetSpec::object(opponents_creature()),
                ],
                deals_its(0, 1, Quantity::Power),
            )
            .with_text("When this Class enters, target creature you control deals damage equal to its power to target creature you don't control."),
        )
        .class_level(
            2,
            "{1}{G}",
            vec![
                Ability::triggered(
                    Trigger::attack(Who::You, 1),
                    vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                    Effect::seq(vec![
                        Effect::pump(0, 1, 0),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                    ]),
                )
                .with_text("Whenever you attack, target attacking creature gets +1/+0 and gains trample until end of turn."),
            ],
        )
        .class_level(
            3,
            "{3}{G}",
            vec![
                Ability::triggered_if(
                    Trigger::step_begins(Step::End, Who::You),
                    you_control_one(creatures_you_control().min_power(4)),
                    vec![],
                    Effect::draw(1),
                )
                .with_text("At the beginning of your end step, if you control a creature with power 4 or greater, draw a card."),
            ],
        )
}
