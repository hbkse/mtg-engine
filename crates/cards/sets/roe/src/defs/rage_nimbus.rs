use crate::helpers::*;
use crate::ids::RAGE_NIMBUS;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Rage Nimbus: Defender, flying
// {1}{R}: Target creature attacks this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAGE_NIMBUS, "Rage Nimbus", "{2}{R}", &["Elemental"], 5, 3)
        .with_keywords(&[Keyword::Defender, Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}")],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::attacks_this_turn_if_able()),
            )
            .with_text("{1}{R}: Target creature attacks this turn if able."),
        )
}
