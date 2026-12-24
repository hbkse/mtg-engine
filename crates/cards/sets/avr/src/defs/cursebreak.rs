use crate::ids::CURSEBREAK;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cursebreak: Destroy target enchantment. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CURSEBREAK, "Cursebreak", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(2),
        ]),
    )
}
