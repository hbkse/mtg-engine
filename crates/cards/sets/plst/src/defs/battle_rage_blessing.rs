use crate::ids::BATTLE_RAGE_BLESSING;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Battle-Rage Blessing: Target creature gains deathtouch and indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BATTLE_RAGE_BLESSING, "Battle-Rage Blessing", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Deathtouch),
            Effect::gain_keyword(Objects::Target(0), Indestructible),
        ]),
    )
}
