use crate::helpers::ANY_COLOR;
use crate::ids::PLASM_CAPTURE;
use mtg_engine_core::ability::{Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Plasm Capture: Counter target spell. At the beginning of your next first main phase, add X mana in any combination of colors, where X is that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PLASM_CAPTURE, "Plasm Capture", "{G}{G}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            // The countered spell's mana value as it last existed (608.2h),
            // including the X it was cast with (107.3f).
            Effect::SetX(Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::ManaValue,
            }),
            Effect::Delayed {
                at: DelayedAt::NextTime(Box::new(Trigger::step_begins(
                    Step::PrecombatMain,
                    Who::You,
                ))),
                effect: Box::new(Effect::produce(ManaProduce::AnyCombination {
                    count: Amount::X,
                    options: ANY_COLOR.to_vec(),
                    colors_of: None,
                })),
                targets: vec![],
                this_turn: false,
            },
        ]),
    )
}
