use crate::helpers::*;
use crate::ids::RATCHET_BOMB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Ratchet Bomb: {T}: Put a charge counter on this artifact.
// {T}, Sacrifice this artifact: Destroy each nonland permanent with mana value equal to the number of charge counters on this artifact.
pub fn card() -> CardDefinition {
    // Rule 608.2h: its last known information, the counters on it as it
    // was sacrificed to pay the cost.
    let charge = Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("charge")),
    };
    CardDefinition::artifact(RATCHET_BOMB, "Ratchet Bomb", "{2}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{T}: Put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::Destroy(Objects::Matching(
                    nonland_permanent().mana_value_amount(charge),
                )),
            )
            .with_text("{T}, Sacrifice this artifact: Destroy each nonland permanent with mana value equal to the number of charge counters on this artifact."),
        )
}
