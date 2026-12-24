use crate::helpers::*;
use crate::ids::RESISTANCE_REUNITED;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Resistance Reunited: Target creature gets +2/+2 until end of turn. Equipped creatures you control gain indestructible until end of turn. (Damage and effects that say "destroy" don't destroy them.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESISTANCE_REUNITED, "Resistance Reunited", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().equipped(true)),
                Keyword::Indestructible,
            ),
        ]),
    )
}
