use crate::helpers::*;
use crate::ids::VIASHIVAN_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Viashivan Dragon: Flying
// {R}: This creature gets +1/+0 until end of turn.
// {G}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHIVAN_DRAGON,
        "Viashivan Dragon",
        "{2}{R}{R}{G}{G}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(vec![mana("{G}")], vec![], Effect::pump_self(0, 1))
            .with_text("{G}: This creature gets +0/+1 until end of turn."),
    )
}
