use crate::helpers::*;
use crate::ids::OVERPROTECT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Overprotect: Target creature you control gets +3/+3 and gains trample, hexproof, and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OVERPROTECT, "Overprotect", "{1}{G}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        ]),
    )
}
