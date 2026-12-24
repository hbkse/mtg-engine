use crate::ids::TRUE_LOVES_KISS;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// True Love's Kiss: Exile target artifact or enchantment.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRUE_LOVES_KISS, "True Love's Kiss", "{2}{W}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[Artifact, Enchantment]),
        )],
        Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::draw(1)]),
    )
}
