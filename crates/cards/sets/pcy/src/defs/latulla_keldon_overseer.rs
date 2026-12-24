use crate::helpers::*;
use crate::ids::LATULLA_KELDON_OVERSEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Latulla, Keldon Overseer: {X}{R}, {T}, Discard two cards: Latulla deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LATULLA_KELDON_OVERSEER,
        "Latulla, Keldon Overseer",
        "{3}{R}{R}",
        &["Human", "Spellshaper"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{X}{R}"),
                Cost::Tap,
                Cost::discard_cards(ObjectFilter::card_in_hand(), 2, vec![]),
            ],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
        .with_text("{X}{R}, {T}, Discard two cards: Latulla deals X damage to any target."),
    )
}
