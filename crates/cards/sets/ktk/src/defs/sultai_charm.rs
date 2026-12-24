use crate::helpers::*;
use crate::ids::SULTAI_CHARM;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sultai Charm: Choose one —
// • Destroy target monocolored creature.
// • Destroy target artifact or enchantment.
// • Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SULTAI_CHARM, "Sultai Charm", "{B}{G}{U}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::creature().monocolored())],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        ),
        (vec![], Effect::seq(vec![Effect::draw(2), discard(1)])),
    ])
}
