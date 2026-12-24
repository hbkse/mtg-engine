use crate::helpers::*;
use crate::ids::ELENDAS_HIEROPHANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Elenda's Hierophant: Flying
// Whenever you gain life, put a +1/+1 counter on this creature.
// When this creature dies, create X 1/1 white Vampire creature tokens with lifelink, where X is its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELENDAS_HIEROPHANT,
        "Elenda's Hierophant",
        "{2}{W}",
        &["Vampire", "Cleric"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            // Rule 608.2h: its power as it last existed.
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("plst", token_ids::VAMPIRE_1_1_WHITE),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            ),
        )
        .with_text("When this creature dies, create X 1/1 white Vampire creature tokens with lifelink, where X is its power."),
    )
}
