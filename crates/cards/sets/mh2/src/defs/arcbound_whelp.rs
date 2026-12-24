use crate::helpers::*;
use crate::ids::ARCBOUND_WHELP;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Arcbound Whelp: Flying
// {R}: This creature gets +1/+0 until end of turn.
// Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCBOUND_WHELP,
        "Arcbound Whelp",
        "{3}{R}",
        &["Dragon"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
    .modular(2)
}
