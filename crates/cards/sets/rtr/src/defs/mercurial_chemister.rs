use crate::helpers::*;
use crate::ids::MERCURIAL_CHEMISTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Mercurial Chemister: {U}, {T}: Draw two cards.
// {R}, {T}, Discard a card: This creature deals damage to target creature equal to the discarded card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCURIAL_CHEMISTER,
        "Mercurial Chemister",
        "{3}{U}{R}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{U}"), Cost::Tap], vec![], Effect::draw(2))
            .with_text("{U}, {T}: Draw two cards."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::ManaValue,
                },
            },
        )
        .with_text("{R}, {T}, Discard a card: This creature deals damage to target creature equal to the discarded card's mana value."),
    )
}
