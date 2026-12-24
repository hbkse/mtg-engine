use crate::ids::TRUTH_OR_CONSEQUENCES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Truth or Consequences: Secret council — Each player secretly votes for truth or consequences, then those votes are revealed. You draw cards equal to the number of truth votes. Then choose an opponent at random. Truth or Consequences deals 3 damage to that player for each consequences vote.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRUTH_OR_CONSEQUENCES, "Truth or Consequences", "{2}{U}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::vote(&["truth", "consequences"]).secretly(),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::votes(0),
            },
            // The only opponent in a two-player game (rule 102.2).
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Scaled(Box::new(Amount::votes(1)), 3),
            },
        ]),
    )
}
