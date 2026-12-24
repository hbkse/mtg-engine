use crate::helpers::*;
use crate::ids::RUBBLEBELT_MAVERICK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rubblebelt Maverick: When this creature enters, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// {G}, Exile this card from your graveyard: Put a +1/+1 counter on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUBBLEBELT_MAVERICK,
        "Rubblebelt Maverick",
        "{G}",
        &["Human", "Detective"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::surveil(2)).with_text("When this creature enters, surveil 2."),
    )
    .with_ability(renew(
        "{G}",
        vec![TargetSpec::creature()],
        plus_one_counter_on(Objects::Target(0)),
        "{G}, Exile this card from your graveyard: Put a +1/+1 counter on target creature. Activate only as a sorcery.",
    ))
}
