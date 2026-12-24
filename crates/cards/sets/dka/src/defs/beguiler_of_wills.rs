use crate::helpers::*;
use crate::ids::BEGUILER_OF_WILLS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Beguiler of Wills: {T}: Gain control of target creature with power less than or equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BEGUILER_OF_WILLS, "Beguiler of Wills", "{3}{U}{U}", &["Human", "Wizard"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().max_power_amount(count(creatures_you_control())),
                )],
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            )
            .with_text("{T}: Gain control of target creature with power less than or equal to the number of creatures you control."),
        )
}
