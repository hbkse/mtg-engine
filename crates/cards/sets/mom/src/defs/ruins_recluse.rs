use crate::helpers::*;
use crate::ids::RUINS_RECLUSE;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Deathtouch, Reach},
};
use mtg_engine_core::card::CardDefinition;

// Ruins Recluse: Reach, deathtouch
// {3}{G}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUINS_RECLUSE, "Ruins Recluse", "{1}{G}", &["Spider"], 1, 1)
        .with_keywords(&[Reach, Deathtouch])
        .with_ability(
            Ability::activated(
                vec![mana("{3}{G}")],
                vec![],
                plus_one_counter(mtg_engine_core::effect::Objects::This),
            )
            .with_text("{3}{G}: Put a +1/+1 counter on this creature."),
        )
}
