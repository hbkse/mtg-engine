use crate::ids::TERASHIS_VERDICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Terashi's Verdict: Destroy target attacking creature with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TERASHIS_VERDICT, "Terashi's Verdict", "{1}{W}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().max_power(3),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
