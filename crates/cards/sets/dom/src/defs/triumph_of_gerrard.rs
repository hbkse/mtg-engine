use crate::helpers::*;
use crate::ids::TRIUMPH_OF_GERRARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Triumph of Gerrard: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Put a +1/+1 counter on target creature you control with the greatest power.
// III — Target creature you control with the greatest power gains flying, first strike, and lifelink until end of turn.
pub fn card() -> CardDefinition {
    let target = || {
        vec![TargetSpec::object(
            creatures_you_control().greatest_power_among_its_controllers(),
        )]
    };
    CardDefinition::saga(TRIUMPH_OF_GERRARD, "Triumph of Gerrard", "{1}{W}")
        .with_ability(
            Ability::chapter(&[1, 2], target(), plus_one_counter(Objects::Target(0)))
                .with_text("I, II — Put a +1/+1 counter on target creature you control with the greatest power."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                target(),
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                    Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                ]),
            )
            .with_text("III — Target creature you control with the greatest power gains flying, first strike, and lifelink until end of turn."),
        )
}
