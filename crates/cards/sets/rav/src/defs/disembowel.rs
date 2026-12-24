use crate::ids::DISEMBOWEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Disembowel: Destroy target creature with mana value X.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISEMBOWEL, "Disembowel", "{X}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().mana_value_amount(Amount::X),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
