use crate::helpers::*;
use crate::ids::DORA_MILAJE_ELITE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dora Milaje Elite: First strike
// When this creature enters, if an opponent controls more lands than you, create a tapped Vibranium token. (It's an artifact with indestructible and "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// Sacrifice this creature: Legendary permanents you control gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    let lands = ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(
        DORA_MILAJE_ELITE,
        "Dora Milaje Elite",
        "{1}{W}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(lands.clone().controlled_by_that_player())),
                        Box::new(count(lands.you_control())),
                    ),
                    n: 1,
                }),
            },
            vec![],
            Effect::create_tokens(token("msc", token_ids::VIBRANIUM), 1).tokens_tapped(),
        )
        .with_text("When this creature enters, if an opponent controls more lands than you, create a tapped Vibranium token."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::gain_keyword(
                Objects::Matching(
                    ObjectFilter::permanent()
                        .supertype(Supertype::Legendary)
                        .you_control(),
                ),
                Keyword::Indestructible,
            ),
        )
        .with_text("Sacrifice this creature: Legendary permanents you control gain indestructible until end of turn."),
    )
}
