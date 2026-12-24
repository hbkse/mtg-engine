use crate::helpers::*;
use crate::ids::GHITU_WAR_CRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ghitu War Cry: {R}: Target creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GHITU_WAR_CRY, "Ghitu War Cry", "{2}{R}").with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::creature()],
            Effect::pump(Objects::Target(0), 1, 0),
        )
        .with_text("{R}: Target creature gets +1/+0 until end of turn."),
    )
}
