use crate::helpers::*;
use crate::ids::COMMISSAR_SEVERINA_RAINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Commissar Severina Raine: Leading from the Front — Whenever Commissar Severina Raine attacks, each opponent loses X life, where X is the number of other attacking creatures.
// Summary Execution — {2}, Sacrifice another creature: You gain 2 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COMMISSAR_SEVERINA_RAINE, "Commissar Severina Raine", "{1}{W}{B}", &["Human", "Soldier"], 2, 2)
        .legendary()
        .with_ability(
            Ability::when_attacks(Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: count(ObjectFilter::creature().attacking().other()),
            })
            .with_text("Leading from the Front — Whenever Commissar Severina Raine attacks, each opponent loses X life, where X is the number of other attacking creatures."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeMatching(creatures_you_control().other())],
                vec![],
                Effect::seq(vec![Effect::gain_life(2), Effect::draw(1)]),
            )
            .with_text("Summary Execution — {2}, Sacrifice another creature: You gain 2 life and draw a card."),
        )
}
