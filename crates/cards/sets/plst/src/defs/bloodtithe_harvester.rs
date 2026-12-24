use crate::helpers::*;
use crate::ids::BLOODTITHE_HARVESTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bloodtithe Harvester: When this creature enters, create a Blood token.
// {T}, Sacrifice this creature: Target creature gets -X/-X until end of turn, where X is twice the number of Blood tokens you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let x = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent()
                    .you_control()
                    .token(true)
                    .subtype("Blood"),
            )),
            -2,
        )
    };
    CardDefinition::creature(
        BLOODTITHE_HARVESTER,
        "Bloodtithe Harvester",
        "{B}{R}",
        &["Vampire"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("vow", token_ids::BLOOD), 1))
            .with_text("When this creature enters, create a Blood token."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: x(),
                toughness: x(),
            },
        )
        .with_text("{T}, Sacrifice this creature: Target creature gets -X/-X until end of turn, where X is twice the number of Blood tokens you control. Activate only as a sorcery."),
    )
}
