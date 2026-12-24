use crate::helpers::*;
use crate::ids::RAVENOUS_AMULET;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Ravenous Amulet: {1}, {T}, Sacrifice a creature: Draw a card and put a soul counter on this artifact. Activate only as a sorcery. {4}, {T}, Sacrifice this artifact: Each opponent loses life equal to the number of soul counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RAVENOUS_AMULET, "Ravenous Amulet", "{2}")
        .with_ability(activated(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("soul"),
                    count: Amount::Fixed(1),
                },
            ]),
            true, false,
            None,).with_text("{1}, {T}, Sacrifice a creature: Draw a card and put a soul counter on this artifact. Activate only as a sorcery."))
        .with_ability(Ability::activated(
            vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("soul")),
                },
            },
        ).with_text("{4}, {T}, Sacrifice this artifact: Each opponent loses life equal to the number of soul counters on this artifact."))
}
