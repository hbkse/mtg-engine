use crate::helpers::*;
use crate::ids::PIPER_OF_THE_SWARM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Piper of the Swarm: Rats you control have menace.
// {1}{B}, {T}: Create a 1/1 black Rat creature token.
// {2}{B}{B}, {T}, Sacrifice three Rats: Gain control of target creature.
pub fn card() -> CardDefinition {
    let rat = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Rat").you_control());
    CardDefinition::creature(
        PIPER_OF_THE_SWARM,
        "Piper of the Swarm",
        "{1}{B}",
        &["Human", "Warlock"],
        1,
        3,
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Rat").you_control(),
        Menace,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("eld", token_ids::RAT_1_1_BLACK), 1),
        )
        .with_text("{1}{B}, {T}: Create a 1/1 black Rat creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}{B}"), Cost::Tap, rat(), rat(), rat()],
            vec![TargetSpec::creature()],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text("{2}{B}{B}, {T}, Sacrifice three Rats: Gain control of target creature."),
    )
}
