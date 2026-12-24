use crate::helpers::*;
use crate::ids::TREVAS_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Treva's Charm: Choose one —
// • Destroy target enchantment.
// • Exile target attacking creature.
// • Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TREVAS_CHARM, "Treva's Charm", "{G}{W}{U}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::exile(Objects::Target(0)),
        ),
        (vec![], loot()),
    ])
}
