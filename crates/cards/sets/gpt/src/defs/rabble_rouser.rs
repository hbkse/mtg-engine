use crate::helpers::*;
use crate::ids::RABBLE_ROUSER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Rabble-Rouser: Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1 counter on it.)
// {R}, {T}: Attacking creatures get +X/+0 until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RABBLE_ROUSER,
        "Rabble-Rouser",
        "{3}{R}",
        &["Goblin", "Shaman"],
        1,
        1,
    )
    .with_ability(Ability::bloodthirst(1))
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![],
            // The attacking creatures as it resolves (611.2c), X being this
            // creature's power then.
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().attacking()),
                power: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{R}, {T}: Attacking creatures get +X/+0 until end of turn, where X is this creature's power."),
    )
}
