use crate::ids::LEAP_OF_FAITH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Leap of Faith: Target creature gains flying until end of turn. Prevent all damage that would be dealt to that creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LEAP_OF_FAITH, "Leap of Faith", "{2}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::DamageShield(DamageShield::to(DamageTo::Target(0))),
        ]),
    )
}
