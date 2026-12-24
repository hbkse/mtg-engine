use crate::helpers::*;
use crate::ids::FAUNSBANE_TROLL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Faunsbane Troll: When this creature enters, create a Monster Role token attached to it.
// {1}, Sacrifice an Aura attached to this creature: This creature fights target creature you don't control. If that creature would die this turn, exile it instead. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAUNSBANE_TROLL,
        "Faunsbane Troll",
        "{2}{B}{G}",
        &["Troll"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(create_role(token_ids::MONSTER, Objects::This))
            .with_text("When this creature enters, create a Monster Role token attached to it."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Aura").attached_to_this()),
            ],
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                exile_instead_of_dying(0),
                Effect::Fight {
                    a: Objects::This,
                    b: Objects::Target(0),
                },
            ]),
        )
        .with_text("{1}, Sacrifice an Aura attached to this creature: This creature fights target creature you don't control. If that creature would die this turn, exile it instead. Activate only as a sorcery."),
    )
}
