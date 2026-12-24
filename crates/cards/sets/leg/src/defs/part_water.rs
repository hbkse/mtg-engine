use crate::ids::PART_WATER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Part Water: X target creatures gain islandwalk until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PART_WATER, "Part Water", "{X}{X}{U}").spell(
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::gain_keyword(Objects::EachTarget, Keyword::Islandwalk),
    )
}
