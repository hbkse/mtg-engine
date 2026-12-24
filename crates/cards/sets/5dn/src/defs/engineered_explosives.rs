use crate::helpers::*;
use crate::ids::ENGINEERED_EXPLOSIVES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Engineered Explosives: Sunburst (This artifact enters with a charge counter on it for each color of mana spent to cast it.)
// {2}, Sacrifice this artifact: Destroy each nonland permanent with mana value equal to the number of charge counters on this artifact.
pub fn card() -> CardDefinition {
    // Rule 608.2h: its last known information, the counters on it as it
    // was sacrificed to pay the cost.
    let charge = Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("charge")),
    };
    CardDefinition::artifact(ENGINEERED_EXPLOSIVES, "Engineered Explosives", "{X}")
        // Rule 702.44a.
        .sunburst()
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{2}")), Cost::SacrificeThis],
                vec![],
                Effect::Destroy(Objects::Matching(
                    nonland_permanent().mana_value_amount(charge),
                )),
            )
            .with_text("{2}, Sacrifice this artifact: Destroy each nonland permanent with mana value equal to the number of charge counters on this artifact."),
        )
}
