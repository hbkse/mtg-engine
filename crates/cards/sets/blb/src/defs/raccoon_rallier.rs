use crate::helpers::*;
use crate::ids::RACCOON_RALLIER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Raccoon Rallier: {T}: Target creature you control gains haste until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RACCOON_RALLIER,
        "Raccoon Rallier",
        "{1}{R}",
        &["Raccoon", "Bard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::gain_keyword(Objects::Target(0), Haste),
        )
        .with_text("{T}: Target creature you control gains haste until end of turn. Activate only as a sorcery."),
    )
}
