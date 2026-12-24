use crate::helpers::*;
use crate::ids::MURKFIEND_LIEGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;

// Murkfiend Liege: Other green creatures you control get +1/+1.
// Other blue creatures you control get +1/+1.
// Untap all green and/or blue creatures you control during each other player's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MURKFIEND_LIEGE,
        "Murkfiend Liege",
        "{2}{G/U}{G/U}{G/U}",
        &["Horror"],
        4,
        4,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().color(Color::Green).other(),
        1,
        1,
    ))
    .with_ability(Ability::anthem(
        creatures_you_control().color(Color::Blue).other(),
        1,
        1,
    ))
    .with_ability(Ability::Static(
        StaticAbility::UntapDuringOtherPlayersUntapSteps {
            filter: creatures_you_control()
                .color(Color::Green)
                .color(Color::Blue),
        },
    ))
}
