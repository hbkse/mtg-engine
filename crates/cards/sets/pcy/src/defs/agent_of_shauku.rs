use crate::helpers::*;
use crate::ids::AGENT_OF_SHAUKU;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Agent of Shauku: {1}{B}, Sacrifice a land: Target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENT_OF_SHAUKU,
        "Agent of Shauku",
        "{1}{B}",
        &["Human", "Mercenary"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text("{1}{B}, Sacrifice a land: Target creature gets +2/+0 until end of turn."),
    )
}
