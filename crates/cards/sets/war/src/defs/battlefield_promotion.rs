use crate::helpers::*;
use crate::ids::BATTLEFIELD_PROMOTION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Battlefield Promotion: Put a +1/+1 counter on target creature. That creature gains first strike until end of turn. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BATTLEFIELD_PROMOTION, "Battlefield Promotion", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_one_counter(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            Effect::gain_life(2),
        ]),
    )
}
