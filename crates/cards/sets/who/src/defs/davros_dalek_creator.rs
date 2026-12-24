use crate::helpers::*;
use crate::ids::DAVROS_DALEK_CREATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};

// Davros, Dalek Creator: Menace
// At the beginning of your end step, create a 3/3 black Dalek artifact creature token with menace if an opponent lost 3 or more life this turn. Then each opponent who lost 3 or more life this turn faces a villainous choice — You draw a card, or that player discards a card.
pub fn card() -> CardDefinition {
    let lost_three = || Condition::AmountAtLeast {
        amount: Amount::SumEvents {
            event: EventFilter::life_lost(Who::Opponent),
            window: Window::ThisTurn,
        },
        n: 3,
    };
    CardDefinition::creature(
        DAVROS_DALEK_CREATOR,
        "Davros, Dalek Creator",
        "{1}{U}{B}{R}",
        &["Alien", "Scientist"],
        3,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        // Rule 603.4: the "if" isn't right after the trigger condition, so
        // it's checked only as the ability resolves.
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::when(
                    lost_three(),
                    Effect::create_tokens(token("who", token_ids::DALEK), 1),
                ),
                Effect::when(
                    lost_three(),
                    Effect::faces_villainous_choice(
                        PlayerRef::EachOpponent,
                        [
                            ("You draw a card", Effect::draw(1)),
                            (
                                "That player discards a card",
                                discard_for(1, PlayerRef::ThatPlayer),
                            ),
                        ],
                    ),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, create a 3/3 black Dalek artifact creature token with menace if an opponent lost 3 or more life this turn. Then each opponent who lost 3 or more life this turn faces a villainous choice — You draw a card, or that player discards a card."),
    )
}
