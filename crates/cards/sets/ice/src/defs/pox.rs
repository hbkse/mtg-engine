use crate::helpers::*;
use crate::ids::POX;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Pox: Each player loses a third of their life, then discards a third of the cards in their hand, then sacrifices a third of the creatures they control of their choice, then sacrifices a third of the lands they control of their choice. Round up each time.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(POX, "Pox", "{B}{B}{B}").spell(vec![], {
        let third = |amount: Amount| Amount::DividedBy {
            of: Box::new(amount),
            divisor: 3,
            round_up: true,
        };
        // Rules 101.4 / 608.2c: each part is one instruction to every
        // player ("that player" is the one each part is for): they choose
        // in turn order, then perform it together; each number is computed
        // as its part begins.
        let sacrifice_third = |filter: ObjectFilter| Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: filter.clone(),
            count: third(count(filter.controlled_by_that_player())),
        };
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::EachPlayer,
                amount: third(Amount::LifeOf(PlayerRef::ThatPlayer)),
            },
            Effect::Discard {
                player: PlayerRef::EachPlayer,
                count: Some(third(count(
                    ObjectFilter::card_in_hand().controlled_by_that_player(),
                ))),
            },
            sacrifice_third(ObjectFilter::creature()),
            sacrifice_third(ObjectFilter::permanent().with_type(CardType::Land)),
        ])
    })
}
