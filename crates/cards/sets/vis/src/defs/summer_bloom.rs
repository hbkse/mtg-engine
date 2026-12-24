use crate::ids::SUMMER_BLOOM;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Summer Bloom: You may play up to three additional lands this turn.
pub fn card() -> CardDefinition {
    // Rule 305.2: each is one additional land play this turn.
    CardDefinition::sorcery(SUMMER_BLOOM, "Summer Bloom", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::this_turn_only(StaticAbility::AdditionalLand),
            Effect::this_turn_only(StaticAbility::AdditionalLand),
            Effect::this_turn_only(StaticAbility::AdditionalLand),
        ]),
    )
}
