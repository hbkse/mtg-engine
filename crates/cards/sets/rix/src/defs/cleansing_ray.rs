use crate::ids::CLEANSING_RAY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cleansing Ray: Choose one —
// • Destroy target Vampire.
// • Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLEANSING_RAY, "Cleansing Ray", "{1}{W}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Vampire"),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
