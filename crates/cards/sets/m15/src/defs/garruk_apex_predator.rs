use crate::helpers::*;
use crate::ids::GARRUK_APEX_PREDATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Garruk, Apex Predator: +1: Destroy another target planeswalker.
// +1: Create a 3/3 black Beast creature token with deathtouch.
// −3: Destroy target creature. You gain life equal to its toughness.
// −8: Target opponent gets an emblem with "Whenever a creature attacks you, it gets +5/+5 and gains trample until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GARRUK_APEX_PREDATOR,
        "Garruk, Apex Predator",
        "{5}{B}{G}",
        "Garruk",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(planeswalker().other())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("+1: Destroy another target planeswalker."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("m15", token_ids::BEAST_3_3_BLACK), 1),
        )
        .with_text("+1: Create a 3/3 black Beast creature token with deathtouch."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Its toughness as it last existed (608.2h).
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Toughness,
                    },
                },
            ]),
        )
        .with_text("−3: Destroy target creature. You gain life equal to its toughness."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![TargetSpec::opponent()],
            // Rule 114.2: the target opponent owns and controls the emblem,
            // so "you" is that player.
            Effect::CreateEmblem {
                player: PlayerRef::Target(0),
                abilities: vec![Ability::triggered(
                    Trigger::attacks(
                        ObjectFilter::creature().attacking_player(ControllerFilter::You),
                    ),
                    vec![],
                    pump_and_grant(Objects::Triggering, 5, 5, Keyword::Trample),
                )
                .with_text("Whenever a creature attacks you, it gets +5/+5 and gains trample until end of turn.")],
            },
        )
        .with_text("−8: Target opponent gets an emblem with \"Whenever a creature attacks you, it gets +5/+5 and gains trample until end of turn.\""),
    )
}
