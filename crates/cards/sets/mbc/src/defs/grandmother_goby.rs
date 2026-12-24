use crate::helpers::*;
use crate::ids::GRANDMOTHER_GOBY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Grandmother Goby: Whenever you cast a noncreature spell, counter that spell. Create a number of 1/1 blue Merfolk creature tokens equal to the amount of mana spent to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRANDMOTHER_GOBY,
        "Grandmother Goby",
        "{2}{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            // Rule 608.2h: the tokens come whether or not the spell could be countered or is still there.
            Effect::seq(vec![
                Effect::counter(Objects::Triggering),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("msh", token_ids::MERFOLK_1_1_BLUE),
                    mana_spent_on(Objects::Triggering),
                ),
            ]),
        )
        .with_text("Whenever you cast a noncreature spell, counter that spell. Create a number of 1/1 blue Merfolk creature tokens equal to the amount of mana spent to cast that spell."),
    )
}
