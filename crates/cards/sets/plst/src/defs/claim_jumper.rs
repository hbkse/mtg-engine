use crate::helpers::*;
use crate::ids::CLAIM_JUMPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Claim Jumper: Vigilance
// When this creature enters, if an opponent controls more lands than you, you may search your library for a Plains card and put it onto the battlefield tapped. Then if an opponent controls more lands than you, repeat this process once. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    let opponent_has_more_lands = || Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(count(lands().controlled_by_that_player())),
                Box::new(count(lands().you_control())),
            ),
            n: 1,
        }),
    };
    // Rule 701.24a: each search leaves the library unshuffled; one shuffle
    // follows if either happened (608.2c).
    let search = || Effect::Optional {
        effect: Box::new(
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Plains"),
                1,
                CardDestination::BattlefieldTapped,
            )
            .without_shuffle(),
        ),
    };
    CardDefinition::creature(CLAIM_JUMPER, "Claim Jumper", "{2}{W}", &["Rabbit", "Mercenary"], 3, 3)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                opponent_has_more_lands(),
                vec![],
                Effect::seq(vec![
                    search(),
                    Effect::when(opponent_has_more_lands(), search()),
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::Searched).by(Who::You),
                            window: Window::ThisResolution,
                        },
                        Effect::Shuffle {
                            player: PlayerRef::Controller,
                        },
                    ),
                ]),
            )
            .with_text("When this creature enters, if an opponent controls more lands than you, you may search your library for a Plains card and put it onto the battlefield tapped. Then if an opponent controls more lands than you, repeat this process once. If you search your library this way, shuffle."),
        )
}
