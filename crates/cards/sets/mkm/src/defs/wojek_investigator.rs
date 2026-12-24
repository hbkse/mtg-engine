use crate::helpers::count;
use crate::ids::WOJEK_INVESTIGATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Wojek Investigator: Flying, vigilance
// At the beginning of your upkeep, investigate once for each opponent who has more cards in hand than you. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOJEK_INVESTIGATOR, "Wojek Investigator", "{2}{W}", &["Angel", "Detective"], 2, 4)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Repeat {
                    times: Amount::CountPlayers {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(Condition::AmountAtLeast {
                            amount: Amount::Minus(
                                Box::new(count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer))),
                                Box::new(count(ObjectFilter::card_in_hand().you_own())),
                            ),
                            n: 1,
                        }),
                    },
                    effect: Box::new(Effect::investigate()),
                },
            )
            .with_text("At the beginning of your upkeep, investigate once for each opponent who has more cards in hand than you."),
        )
}
