use crate::helpers::*;
use crate::ids::DWYNENS_ELITE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dwynen's Elite: When this creature enters, if you control another Elf, create a 1/1 green Elf Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWYNENS_ELITE,
        "Dwynen's Elite",
        "{1}{G}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::triggered_if(
        Trigger::this_enters(),
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Elf")
                        .you_control()
                        .other(),
                ),
                what: Aggregate::Count,
            },
            n: 1,
        },
        vec![],
        Effect::create_tokens(
            token("fdn", token_ids::ELF_WARRIOR_1_1_GREEN),
            1,
        ),
    ).with_text("When this creature enters, if you control another Elf, create a 1/1 green Elf Warrior creature token."))
}
