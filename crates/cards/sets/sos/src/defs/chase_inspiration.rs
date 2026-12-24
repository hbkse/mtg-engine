use crate::ids::CHASE_INSPIRATION;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Chase Inspiration: Target creature you control gets +0/+3 and gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHASE_INSPIRATION, "Chase Inspiration", "{U}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::pump(0, 0, 3),
            Effect::gain_keyword(Objects::Target(0), Hexproof),
        ]),
    )
}
