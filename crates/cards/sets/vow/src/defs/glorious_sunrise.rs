use crate::helpers::*;
use crate::ids::GLORIOUS_SUNRISE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Glorious Sunrise: At the beginning of combat on your turn, choose one —
// • Creatures you control get +1/+1 and gain trample until end of turn.
// • Target land gains "{T}: Add {G}{G}{G}" until end of turn.
// • Draw a card if you control a creature with power 3 or greater.
// • You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GLORIOUS_SUNRISE, "Glorious Sunrise", "{3}{G}{G}").with_ability(
        Ability::triggered_modal(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            None,
            vec![
                (
                    vec![],
                    Effect::seq(vec![
                        pump_team(1, 1),
                        Effect::gain_keyword(
                            Objects::Matching(creatures_you_control()),
                            Keyword::Trample,
                        ),
                    ]),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Land),
                    )],
                    Effect::gain_ability(
                        Objects::Target(0),
                        mana_ability(
                            vec![Cost::Tap],
                            Effect::produce(ManaProduce::Fixed(vec![
                                ManaType::Green,
                                ManaType::Green,
                                ManaType::Green,
                            ])),
                        ),
                    ),
                ),
                (
                    vec![],
                    Effect::when(
                        control_at_least(creatures_you_control().min_power(3), 1),
                        Effect::draw(1),
                    ),
                ),
                (vec![], Effect::gain_life(3)),
            ],
            false,
        )
        .with_text("At the beginning of combat on your turn, choose one —\n• Creatures you control get +1/+1 and gain trample until end of turn.\n• Target land gains \"{T}: Add {G}{G}{G}\" until end of turn.\n• Draw a card if you control a creature with power 3 or greater.\n• You gain 3 life."),
    )
}
