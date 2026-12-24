use crate::helpers::*;
use crate::ids::DAIN_IRONFOOT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dáin Ironfoot: When Dáin enters, create a colorless Equipment artifact token named Axe with "Equipped creature gets +1/+0" and equip {2}. When you do, attach it to target creature you control.
// Whenever Dáin attacks, each equipped attacking creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAIN_IRONFOOT,
        "Dáin Ironfoot",
        "{2}{R}",
        &["Dwarf", "Warrior"],
        1,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::create_tokens(token("hob", token_ids::AXE), 1).named("created"),
            // Rule 603.12: "when you do" triggers if the token was created;
            // "it" is the token ("created").
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("created"),
                    n: 1,
                },
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature().you_control()],
                    effect: Box::new(Effect::Attach {
                        what: Objects::named("created"),
                        to: Objects::Target(0),
                    }),
                },
            ),
        ]))
        .with_text("When Dáin enters, create a colorless Equipment artifact token named Axe with \"Equipped creature gets +1/+0\" and equip {2}. When you do, attach it to target creature you control."),
    )
    .with_ability(
        Ability::when_attacks(Effect::gain_keyword(
            Objects::Matching(ObjectFilter::creature().equipped(true).attacking()),
            DoubleStrike,
        ))
        .with_text("Whenever Dáin attacks, each equipped attacking creature gains double strike until end of turn."),
    )
}
