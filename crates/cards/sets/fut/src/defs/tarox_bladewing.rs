use crate::ids::TAROX_BLADEWING;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Tarox Bladewing: Flying, haste
// Grandeur — Discard another card named Tarox Bladewing: Tarox Bladewing gets +X/+X until end of turn, where X is its power.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        TAROX_BLADEWING,
        "Tarox Bladewing",
        "{2}{R}{R}{R}",
        &["Dragon"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().named("Tarox Bladewing"),
            )],
            vec![],
            // Rule 608.2h: X is its power as the ability resolves.
            Effect::Pump {
                what: Objects::This,
                power: x(),
                toughness: x(),
            },
        )
        .with_text("Grandeur — Discard another card named Tarox Bladewing: Tarox Bladewing gets +X/+X until end of turn, where X is its power."),
    )
}
