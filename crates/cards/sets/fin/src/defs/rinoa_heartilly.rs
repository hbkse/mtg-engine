use crate::helpers::*;
use crate::ids::RINOA_HEARTILLY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rinoa Heartilly: When Rinoa Heartilly enters, create Angelo, a legendary 1/1 green and white Dog creature token.
// Angelo Cannon — Whenever Rinoa Heartilly attacks, another target creature you control gets +1/+1 until end of turn for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RINOA_HEARTILLY,
        "Rinoa Heartilly",
        "{3}{G}{W}",
        &["Human", "Rebel", "Warlock"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("fin", token_ids::ANGELO), 1))
            .with_text("When Rinoa Heartilly enters, create Angelo, a legendary 1/1 green and white Dog creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::Pump {
                what: Objects::Target(0),
                power: count(creatures_you_control()),
                toughness: count(creatures_you_control()),
            },
        )
        .with_text("Angelo Cannon — Whenever Rinoa Heartilly attacks, another target creature you control gets +1/+1 until end of turn for each creature you control."),
    )
}
