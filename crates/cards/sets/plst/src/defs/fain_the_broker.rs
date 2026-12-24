use crate::helpers::*;
use crate::ids::FAIN_THE_BROKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fain, the Broker: {T}, Sacrifice a creature: Put two +1/+1 counters on target creature.
// {T}, Remove a counter from a creature you control: Create a Treasure token.
// {T}, Sacrifice an artifact: Create a 2/1 white and black Inkling creature token with flying.
// {3}{B}: Untap Fain.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAIN_THE_BROKER,
        "Fain, the Broker",
        "{2}{B}",
        &["Human", "Warlock"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeMatching(ObjectFilter::creature())],
            vec![TargetSpec::creature()],
            plus_one(Objects::Target(0), 2),
        )
        .with_text("{T}, Sacrifice a creature: Put two +1/+1 counters on target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                // Rule 122.1: a counter of any kind.
                Cost::RemoveCountersFrom {
                    from: creatures_you_control(),
                    counter: None,
                    count: Amount::Fixed(1),
                    one_object: false,
                },
            ],
            vec![],
            Effect::create_tokens(token("stx", token_ids::TREASURE), 1),
        )
        .with_text("{T}, Remove a counter from a creature you control: Create a Treasure token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![],
            Effect::create_tokens(token("stx", token_ids::INKLING_2_1_WHITE_BLACK), 1),
        )
        .with_text("{T}, Sacrifice an artifact: Create a 2/1 white and black Inkling creature token with flying."),
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{B}")], vec![], Effect::Untap(Objects::This))
            .with_text("{3}{B}: Untap Fain."),
    )
}
