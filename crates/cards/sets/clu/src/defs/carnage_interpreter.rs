use crate::helpers::*;
use crate::ids::CARNAGE_INTERPRETER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Carnage Interpreter: When this creature enters, discard your hand, then investigate four times. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// As long as you have one or fewer cards in hand, this creature gets +2/+2 and has menace.
pub fn card() -> CardDefinition {
    let one_or_fewer_in_hand = || {
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_hand().you_own()),
            n: 2,
        }))
    };
    CardDefinition::creature(CARNAGE_INTERPRETER, "Carnage Interpreter", "{1}{B/R}{B/R}", &["Devil", "Detective"], 3, 3)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::investigate_by(PlayerRef::Controller, Amount::Fixed(4)),
            ]))
            .with_text("When this creature enters, discard your hand, then investigate four times. (To investigate, create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")"),
        )
        .with_ability(Ability::as_long_as(
            one_or_fewer_in_hand(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ))
        .with_ability(Ability::as_long_as(
            one_or_fewer_in_hand(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Menace)),
            },
        ))
}
