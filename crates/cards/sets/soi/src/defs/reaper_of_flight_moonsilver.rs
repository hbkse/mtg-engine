use crate::helpers::*;
use crate::ids::REAPER_OF_FLIGHT_MOONSILVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Reaper of Flight Moonsilver: Flying
// Delirium — Sacrifice another creature: This creature gets +2/+1 until end of turn. Activate only if there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REAPER_OF_FLIGHT_MOONSILVER,
        "Reaper of Flight Moonsilver",
        "{3}{W}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(delirium()),
            ..ActivatedAbility::new(
                vec![Cost::SacrificeMatching(creatures_you_control().other())],
                vec![],
                Effect::pump_self(2, 1),
            )
        })
        .with_text("Delirium — Sacrifice another creature: This creature gets +2/+1 until end of turn. Activate only if there are four or more card types among cards in your graveyard."),
    )
}
