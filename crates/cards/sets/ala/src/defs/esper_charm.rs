use crate::helpers::*;
use crate::ids::ESPER_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Esper Charm: Choose one —
// • Destroy target enchantment.
// • Draw two cards.
// • Target player discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ESPER_CHARM, "Esper Charm", "{W}{U}{B}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (vec![], Effect::draw(2)),
        (
            vec![TargetSpec::player()],
            discard_for(2, PlayerRef::Target(0)),
        ),
    ])
}
