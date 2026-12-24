use crate::helpers::*;
use crate::ids::BIOSYNTHIC_BURST;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Biosynthic Burst: Put a +1/+1 counter on target creature you control. It gains reach, trample, and indestructible until end of turn. Untap it. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BIOSYNTHIC_BURST, "Biosynthic Burst", "{1}{G}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            plus_counter(0),
            Effect::gain_keyword(Objects::Target(0), Reach),
            Effect::gain_keyword(Objects::Target(0), Trample),
            Effect::gain_keyword(Objects::Target(0), Indestructible),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
