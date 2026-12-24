use crate::ids::POWER_WORD_KILL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Power Word Kill: Destroy target non-Angel, non-Demon, non-Devil, non-Dragon creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(POWER_WORD_KILL, "Power Word Kill", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .not_subtype("Angel")
                .not_subtype("Demon")
                .not_subtype("Devil")
                .not_subtype("Dragon"),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
