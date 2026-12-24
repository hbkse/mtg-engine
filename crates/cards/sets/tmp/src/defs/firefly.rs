use crate::helpers::*;
use crate::ids::FIREFLY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Firefly: Flying
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIREFLY, "Firefly", "{3}{R}", &["Insect"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
                .with_text("{R}: This creature gets +1/+0 until end of turn."),
        )
}
