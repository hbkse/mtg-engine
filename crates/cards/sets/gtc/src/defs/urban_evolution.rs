use crate::ids::URBAN_EVOLUTION;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Urban Evolution: Draw three cards. You may play an additional land this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(URBAN_EVOLUTION, "Urban Evolution", "{3}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            Effect::this_turn_only(StaticAbility::AdditionalLand),
        ]),
    )
}
