use crate::helpers::*;
use crate::ids::TYRANTS_CHOICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tyrant's Choice: Will of the council — Starting with you, each player votes for death or torture. If death gets more votes, each opponent sacrifices a creature of their choice. If torture gets more votes or the vote is tied, each opponent loses 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TYRANTS_CHOICE, "Tyrant's Choice", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::vote(&["death", "torture"]),
            Effect::If {
                condition: Condition::more_votes(0, 1),
                then: Box::new(Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                }),
                otherwise: Some(Box::new(lose(4, PlayerRef::EachOpponent))),
            },
        ]),
    )
}
