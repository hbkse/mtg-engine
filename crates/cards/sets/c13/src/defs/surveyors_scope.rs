use crate::helpers::*;
use crate::ids::SURVEYORS_SCOPE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Surveyor's Scope: {T}, Exile this artifact: Search your library for up to X basic land cards, where X is the number of players who control at least two more lands than you. Put those cards onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    // The players who control at least two more lands than you.
    let players = Amount::CountPlayers {
        players: PlayerRef::EachPlayer,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(count(lands().controlled_by_that_player())),
                Box::new(count(lands().you_control())),
            ),
            n: 2,
        }),
    };
    CardDefinition::artifact(SURVEYORS_SCOPE, "Surveyor's Scope", "{2}").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::ExileThis],
            vec![],
            Effect::Search {
                filter: ObjectFilter::basic_land_card_in_library(),
                max: players,
                together: vec![],
                destination: CardDestination::Battlefield,
                shuffle: true,
            },
        )
        .with_text("{T}, Exile this artifact: Search your library for up to X basic land cards, where X is the number of players who control at least two more lands than you. Put those cards onto the battlefield, then shuffle."),
    )
}
