use crate::ids::ADAMANT_WILL;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Adamant Will: Target creature gets +2/+2 and gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ADAMANT_WILL, "Adamant Will", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Indestructible),
        ]),
    )
}
