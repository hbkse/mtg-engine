use crate::helpers::*;
use crate::ids::NADIER_AGENT_OF_THE_DUSKENEL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nadier, Agent of the Duskenel: Whenever a token you control leaves the battlefield, put a +1/+1 counter on Nadier.
// When Nadier leaves the battlefield, create a number of 1/1 green Elf Warrior creature tokens equal to its power.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NADIER_AGENT_OF_THE_DUSKENEL,
        "Nadier, Agent of the Duskenel",
        "{5}{B}",
        &["Elf", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::permanent().token(true).you_control()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever a token you control leaves the battlefield, put a +1/+1 counter on Nadier."),
    )
    .with_ability(
        // Rule 603.10a: its power as it last existed on the battlefield.
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("cmr", token_ids::ELF_WARRIOR_1_1_GREEN),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            ),
        )
        .with_text("When Nadier leaves the battlefield, create a number of 1/1 green Elf Warrior creature tokens equal to its power."),
    )
}
