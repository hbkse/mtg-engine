use crate::helpers::*;
use crate::ids::ORCISH_CAPTAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Orcish Captain: {1}: Flip a coin. If you win the flip, target Orc creature gets +2/+0 until end of turn. If you lose the flip, it gets -0/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORCISH_CAPTAIN,
        "Orcish Captain",
        "{R}",
        &["Orc", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(ObjectFilter::creature().subtype("Orc"))],
            Effect::flip_coin(Some(Effect::pump(0, 2, 0)), Some(Effect::pump(0, 0, -2))),
        )
        .with_text("{1}: Flip a coin. If you win the flip, target Orc creature gets +2/+0 until end of turn. If you lose the flip, it gets -0/-2 until end of turn."),
    )
}
