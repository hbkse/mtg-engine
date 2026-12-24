use crate::helpers::*;
use crate::ids::ELENDA_THE_DUSK_ROSE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Elenda, the Dusk Rose: Lifelink
// Whenever another creature dies, put a +1/+1 counter on Elenda.
// When Elenda dies, create X 1/1 white Vampire creature tokens with lifelink, where X is Elenda's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELENDA_THE_DUSK_ROSE,
        "Elenda, the Dusk Rose",
        "{2}{W}{B}",
        &["Vampire", "Knight"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("Whenever another creature dies, put a +1/+1 counter on Elenda."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            // Rule 608.2h: its power as it last existed.
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("rix", token_ids::VAMPIRE_1_1_WHITE),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            ),
        )
        .with_text("When Elenda dies, create X 1/1 white Vampire creature tokens with lifelink, where X is Elenda's power."),
    )
}
