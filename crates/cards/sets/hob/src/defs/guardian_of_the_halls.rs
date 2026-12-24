use crate::helpers::*;
use crate::ids::GUARDIAN_OF_THE_HALLS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Guardian of the Halls: Trample
// {5}{G}{G}: Put three +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_OF_THE_HALLS,
        "Guardian of the Halls",
        "{1}{G}",
        &["Elf", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::activated(
            vec![mana("{5}{G}{G}")],
            vec![],
            Effect::plus_one_counters_on_self(3),
        )
        .with_text("{5}{G}{G}: Put three +1/+1 counters on this creature."),
    )
}
