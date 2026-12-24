use crate::helpers::*;
use crate::ids::ANT_MAN_SCOTT_LANG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Ant-Man, Scott Lang: {4}: Put a +1/+1 counter on Ant-Man.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANT_MAN_SCOTT_LANG,
        "Ant-Man, Scott Lang",
        "{1}{W}",
        &["Human", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(vec![mana("{4}")], vec![], plus_one_counter(Objects::This))
            .with_text("{4}: Put a +1/+1 counter on Ant-Man."),
    )
}
