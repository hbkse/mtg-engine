use crate::helpers::*;
use crate::ids::PREACHER_OF_THE_SCHISM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Preacher of the Schism: Deathtouch
// Whenever this creature attacks the player with the most life or tied for most life, create a 1/1 white Vampire creature token with lifelink.
// Whenever this creature attacks while you have the most life or are tied for most life, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    // "Has the most life or is tied for it": no player has more life.
    let at_least_everyone = |of: PlayerRef| Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::LifeOf(of)),
            Box::new(Amount::GreatestForPlayers {
                players: PlayerRef::EachPlayer,
                amount: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
            }),
        ),
        n: 0,
    };
    CardDefinition::creature(
        PREACHER_OF_THE_SCHISM,
        "Preacher of the Schism",
        "{2}{B}",
        &["Vampire", "Cleric"],
        2,
        4,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        // Rule 508.1b: attacking a player, not a planeswalker.
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: Condition::All(vec![
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::creature().attacking_player(ControllerFilter::Any),
                    },
                    at_least_everyone(PlayerRef::DefendingPlayer),
                ]),
            },
            vec![],
            Effect::create_tokens(token("lci", token_ids::VAMPIRE_1_1_WHITE), 1),
        )
        .with_text("Whenever this creature attacks the player with the most life or tied for most life, create a 1/1 white Vampire creature token with lifelink."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: at_least_everyone(PlayerRef::Controller),
            },
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever this creature attacks while you have the most life or are tied for most life, you draw a card and you lose 1 life."),
    )
}
