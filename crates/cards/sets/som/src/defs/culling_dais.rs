use crate::helpers::*;
use crate::ids::CULLING_DAIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Culling Dais: {T}, Sacrifice a creature: Put a charge counter on this artifact.
// {1}, Sacrifice this artifact: Draw a card for each charge counter on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CULLING_DAIS, "Culling Dais", "{2}")
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::creature()),
                ],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{T}, Sacrifice a creature: Put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![],
                // Rule 608.2h: the counters as it last existed.
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("charge")),
                    },
                },
            )
            .with_text("{1}, Sacrifice this artifact: Draw a card for each charge counter on this artifact."),
        )
}
