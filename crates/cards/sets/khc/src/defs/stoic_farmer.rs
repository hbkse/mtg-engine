use crate::helpers::*;
use crate::ids::STOIC_FARMER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Stoic Farmer: When this creature enters, search your library for a basic Plains card and reveal it. If an opponent controls more lands than you, put it onto the battlefield tapped. Otherwise, put it into your hand. Then shuffle.
// Foretell {1}{W} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    let search = |destination| {
        Effect::search_library(
            ObjectFilter::basic_land_card_in_library().subtype("Plains"),
            1,
            destination,
        )
    };
    CardDefinition::creature(
        STOIC_FARMER,
        "Stoic Farmer",
        "{3}{W}",
        &["Dwarf", "Peasant"],
        3,
        3,
    )
    .with_ability(
        // Not an intervening "if": judged as the ability resolves.
        Ability::when_enters(Effect::if_else(
            Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(lands().controlled_by_that_player())),
                        Box::new(count(lands().you_control())),
                    ),
                    n: 1,
                }),
            },
            search(CardDestination::BattlefieldTapped),
            search(CardDestination::Hand),
        ))
        .with_text("When this creature enters, search your library for a basic Plains card and reveal it. If an opponent controls more lands than you, put it onto the battlefield tapped. Otherwise, put it into your hand. Then shuffle."),
    )
    .with_ability(Ability::foretell("{1}{W}"))
}
