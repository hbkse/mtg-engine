use crate::helpers::*;
use crate::ids::CHAOTIC_BACKLASH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chaotic Backlash: Chaotic Backlash deals damage to target player equal to twice the number of white and/or blue permanents they control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHAOTIC_BACKLASH, "Chaotic Backlash", "{4}{R}").spell(
        vec![TargetSpec::player()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            // Each permanent is counted once, whichever of the colours it is.
            amount: Amount::Scaled(
                Box::new(count(
                    ObjectFilter::permanent()
                        .color(Color::White)
                        .color(Color::Blue)
                        .controlled_by_target(0),
                )),
                2,
            ),
        },
    )
}
