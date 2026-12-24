use crate::helpers::*;
use crate::ids::SCHOLARSHIP_SPONSOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scholarship Sponsor: When this creature enters, each player who controls fewer lands than the player who controls the most lands searches their library for a number of basic land cards less than or equal to the difference, puts those cards onto the battlefield tapped, then shuffles.
pub fn card() -> CardDefinition {
    let theirs = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .controlled_by_that_player(),
        )
    };
    let difference = || {
        Amount::Minus(
            Box::new(Amount::GreatestForPlayers {
                players: PlayerRef::EachPlayer,
                amount: Box::new(theirs()),
            }),
            Box::new(theirs()),
        )
    };
    CardDefinition::creature(
        SCHOLARSHIP_SPONSOR,
        "Scholarship Sponsor",
        "{3}{W}",
        &["Human", "Advisor"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            // Rule 701.23b: they may find fewer.
            effect: Box::new(Effect::when(
                Condition::AmountAtLeast {
                    amount: difference(),
                    n: 1,
                },
                Effect::Search {
                    filter: ObjectFilter::basic_land_card_in_library(),
                    max: difference(),
                    together: vec![],
                    destination: CardDestination::BattlefieldTapped,
                    shuffle: true,
                },
            )),
        })
        .with_text("When this creature enters, each player who controls fewer lands than the player who controls the most lands searches their library for a number of basic land cards less than or equal to the difference, puts those cards onto the battlefield tapped, then shuffles."),
    )
}
