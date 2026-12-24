use crate::helpers::*;
use crate::ids::BRAVE_KIN_DUO;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Brave-Kin Duo: {1}, {T}: Target creature gets +1/+1 until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAVE_KIN_DUO,
        "Brave-Kin Duo",
        "{W}",
        &["Rabbit", "Mouse"],
        1,
        1,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text(
            "{1}, {T}: Target creature gets +1/+1 until end of turn. Activate only as a sorcery.",
        ),
    )
}
