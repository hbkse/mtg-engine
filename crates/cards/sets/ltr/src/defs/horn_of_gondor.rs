use crate::helpers::*;
use crate::ids::HORN_OF_GONDOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Horn of Gondor: When Horn of Gondor enters, create a 1/1 white Human Soldier creature token.
// {3}, {T}: Create X 1/1 white Human Soldier creature tokens, where X is the number of Humans you control.
pub fn card() -> CardDefinition {
    let soldiers = |n: Amount| {
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("ltr", token_ids::HUMAN_SOLDIER_1_1_WHITE),
            n,
        )
    };
    CardDefinition::artifact(HORN_OF_GONDOR, "Horn of Gondor", "{3}")
        .legendary()
        .with_ability(
            Ability::when_enters(soldiers(Amount::Fixed(1)))
                .with_text("When Horn of Gondor enters, create a 1/1 white Human Soldier creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                soldiers(count(
                    ObjectFilter::permanent().subtype("Human").you_control(),
                )),
            )
            .with_text("{3}, {T}: Create X 1/1 white Human Soldier creature tokens, where X is the number of Humans you control."),
        )
}
