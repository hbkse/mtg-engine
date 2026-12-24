use crate::helpers::*;
use crate::ids::NATURAL_BALANCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Natural Balance: Each player who controls six or more lands chooses five lands they control and sacrifices the rest. Each player who controls four or fewer lands may search their library for up to X basic land cards and put them onto the battlefield, where X is five minus the number of lands they control. Then each player who searched their library this way shuffles.
pub fn card() -> CardDefinition {
    let theirs = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .controlled_by_that_player(),
        )
    };
    let missing = || Amount::Minus(Box::new(Amount::Fixed(5)), Box::new(theirs()));
    CardDefinition::sorcery(NATURAL_BALANCE, "Natural Balance", "{2}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                count: Amount::at_least_zero(Amount::Plus(Box::new(theirs()), -5)),
            },
            Effect::each_player_may_find(
                PlayerRef::EachPlayer,
                Some(Condition::AmountAtLeast {
                    amount: missing(),
                    n: 1,
                }),
                Effect::Search {
                    filter: ObjectFilter::basic_land_card_in_library(),
                    max: missing(),
                    together: vec![],
                    destination: CardDestination::Battlefield,
                    shuffle: true,
                },
            ),
        ]),
    )
}
