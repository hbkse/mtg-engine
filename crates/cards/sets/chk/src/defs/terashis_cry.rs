use crate::ids::TERASHIS_CRY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Terashi's Cry: Tap up to three target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TERASHIS_CRY, "Terashi's Cry", "{3}{W}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
            Effect::Tap(Objects::EachTarget),
        )
}
