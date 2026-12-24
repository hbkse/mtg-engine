use crate::helpers::*;
use crate::ids::ADIPOSE_OFFSPRING;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};

// Adipose Offspring: Emerge {5}{W} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// When this creature enters, create a 2/2 white Alien creature token. If this creature's emerge cost was paid, instead create X of those tokens, where X is the sacrificed creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ADIPOSE_OFFSPRING, "Adipose Offspring", "{3}{W}", &["Alien"], 2, 2)
    .with_ability(Ability::emerge("{5}{W}"))
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("who", token_ids::ALIEN_2_2_WHITE),
            Amount::IfElse {
                condition: Box::new(Condition::AlternativeCostPaid(AlternativeCost::Emerge)),
                // Rule 608.2h: as it last existed on the battlefield.
                then: Box::new(Amount::Quantity {
                    of: Objects::SacrificedForCost,
                    what: Quantity::Toughness,
                }),
                otherwise: Box::new(Amount::Fixed(1)),
            },
        ))
        .with_text("When this creature enters, create a 2/2 white Alien creature token. If this creature's emerge cost was paid, instead create X of those tokens, where X is the sacrificed creature's toughness."),
    )
}
