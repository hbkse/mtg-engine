use crate::ids::SCATTERING_STROKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scattering Stroke: Counter target spell. Clash with an opponent. If you win, at the beginning of your next main phase, you may add an amount of {C} equal to that spell's mana value. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCATTERING_STROKE, "Scattering Stroke", "{2}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            // The spell's mana value, fixed now (608.2h).
            Effect::SetX(Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::ManaValue,
            }),
            Effect::counter(0),
            Effect::clash(),
            Effect::when(
                Condition::won_clash(),
                // Rule 603.7: you choose whether to add the mana as the
                // delayed trigger resolves; all of it or none.
                Effect::Delayed {
                    at: mtg_engine_core::state::DelayedAt::NextTime(Box::new(Trigger::AnyOf(
                        vec![
                            Trigger::step_begins(
                                mtg_engine_core::turn::Step::PrecombatMain,
                                Who::You,
                            ),
                            Trigger::step_begins(
                                mtg_engine_core::turn::Step::PostcombatMain,
                                Who::You,
                            ),
                        ],
                    ))),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::produce(ManaProduce::ChoiceCounted {
                            options: vec![mtg_engine_core::mana::ManaType::Colorless],
                            count: Amount::X,
                        })),
                    }),
                    targets: vec![],
                    this_turn: false,
                },
            ),
        ]),
    )
}
