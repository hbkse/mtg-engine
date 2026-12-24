use crate::ids::CRUSHING_CANOPY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crushing Canopy: Choose one —
// • Destroy target creature with flying.
// • Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRUSHING_CANOPY, "Crushing Canopy", "{2}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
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
