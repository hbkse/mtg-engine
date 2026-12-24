use crate::helpers::*;
use crate::ids::MAGMATIC_SINKHOLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Magmatic Sinkhole: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Magmatic Sinkhole deals 5 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAGMATIC_SINKHOLE, "Magmatic Sinkhole", "{5}{R}")
        .with_keywords(&[Keyword::Delve])
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::damage(5, 0),
        )
}
