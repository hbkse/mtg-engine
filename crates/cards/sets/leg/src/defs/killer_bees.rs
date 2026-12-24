use crate::helpers::*;
use crate::ids::KILLER_BEES;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Killer Bees: Flying
// {G}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KILLER_BEES, "Killer Bees", "{1}{G}{G}", &["Insect"], 0, 1)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(vec![mana("{G}")], vec![], Effect::pump_self(1, 1))
                .with_text("{G}: This creature gets +1/+1 until end of turn."),
        )
}
