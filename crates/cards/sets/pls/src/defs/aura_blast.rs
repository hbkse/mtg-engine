use crate::ids::AURA_BLAST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aura Blast: Destroy target enchantment.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AURA_BLAST, "Aura Blast", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::draw(1)]),
    )
}
