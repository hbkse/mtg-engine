use crate::helpers::*;
use crate::ids::ARMORER_GUILDMAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Armorer Guildmage: {B}, {T}: Target creature gets +1/+0 until end of turn.
// {G}, {T}: Target creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORER_GUILDMAGE,
        "Armorer Guildmage",
        "{R}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 0),
        )
        .with_text("{B}, {T}: Target creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 0, 1),
        )
        .with_text("{G}, {T}: Target creature gets +0/+1 until end of turn."),
    )
}
