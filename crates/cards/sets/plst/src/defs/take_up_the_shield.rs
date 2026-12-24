use crate::helpers::*;
use crate::ids::TAKE_UP_THE_SHIELD;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Take Up the Shield: Put a +1/+1 counter on target creature. It gains lifelink and indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAKE_UP_THE_SHIELD, "Take Up the Shield", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_counter(0),
            Effect::gain_keyword(Objects::Target(0), Lifelink),
            Effect::gain_keyword(Objects::Target(0), Indestructible),
        ]),
    )
}
