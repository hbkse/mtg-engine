use crate::helpers::*;
use crate::ids::VODALIAN_ILLUSIONIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vodalian Illusionist: {U}{U}, {T}: Target creature phases out. (While it's phased out, it's treated as though it doesn't exist. It phases in before its controller untaps during their next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VODALIAN_ILLUSIONIST,
        "Vodalian Illusionist",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::phase_out(Objects::Target(0)),
        )
        .with_text("{U}{U}, {T}: Target creature phases out."),
    )
}
