use crate::helpers::*;
use crate::ids::PRISONERS_DILEMMA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Prisoner's Dilemma: Each opponent secretly chooses silence or snitch, then the choices are revealed. If each opponent chose silence, Prisoner's Dilemma deals 4 damage to each of them. If each opponent chose snitch, Prisoner's Dilemma deals 8 damage to each of them. Otherwise, Prisoner's Dilemma deals 12 damage to each opponent who chose silence.
// Flashback {5}{R}{R}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRISONERS_DILEMMA, "Prisoner's Dilemma", "{3}{R}{R}")
        .spell(
            vec![],
            // The one opponent's choice is every opponent's, revealed as soon
            // as it's made: silence is 4 damage, snitch 8, and the last case
            // (some of each) can't happen.
            Effect::ChosenBy {
                chooser: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChoiceOf(vec![
                    damage_each_opponent(4),
                    damage_each_opponent(8),
                ])),
            },
        )
        .with_ability(Ability::flashback("{5}{R}{R}"))
}
