use crate::helpers::*;
use crate::ids::RIVERGUARDS_REFLEXES;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Riverguard's Reflexes: Target creature gets +2/+2 and gains first strike until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIVERGUARDS_REFLEXES, "Riverguard's Reflexes", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            pump_and_grant(0, 2, 2, FirstStrike),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
