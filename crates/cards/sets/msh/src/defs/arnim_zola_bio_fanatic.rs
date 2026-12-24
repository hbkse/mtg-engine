use crate::helpers::*;
use crate::ids::ARNIM_ZOLA_BIO_FANATIC;
use crate::token_ids;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Arnim Zola, Bio-Fanatic: {3}, {T}: Create a tapped 2/1 black Villain creature token with menace. Activate only if there are two or more creature cards in your graveyard. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARNIM_ZOLA_BIO_FANATIC,
        "Arnim Zola, Bio-Fanatic",
        "{2}{B}",
        &["Scientist", "Villain"],
        2,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        // Rule 602.5b: the activation restriction.
        activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("msh", token_ids::VILLAIN)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
            false,
            false,
            Some(Condition::AmountAtLeast {
                amount: count(creature_card_in_your_graveyard()),
                n: 2,
            }),
        )
        .with_text("{3}, {T}: Create a tapped 2/1 black Villain creature token with menace. Activate only if there are two or more creature cards in your graveyard."),
    )
}
