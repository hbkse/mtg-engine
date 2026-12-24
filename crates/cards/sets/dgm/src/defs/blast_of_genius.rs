use crate::helpers::*;
use crate::ids::BLAST_OF_GENIUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Blast of Genius: Choose any target. Draw three cards, then discard a card. Blast of Genius deals damage equal to the discarded card's mana value to that permanent or player.
pub fn card() -> CardDefinition {
    // Rule 608.2h: the damage is the mana value of the card discarded this
    // way (an {X} in its cost is 0 in the graveyard, rule 107.3g).
    CardDefinition::sorcery(BLAST_OF_GENIUS, "Blast of Genius", "{4}{U}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::draw(3),
            discard_for(1, PlayerRef::Controller).named("discarded"),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Aggregate {
                    over: Objects::named("discarded"),
                    what: Aggregate::TotalManaValue,
                },
            },
        ]),
    )
}
