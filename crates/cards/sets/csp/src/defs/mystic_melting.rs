use crate::ids::MYSTIC_MELTING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mystic Melting: Destroy target artifact or enchantment.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MYSTIC_MELTING, "Mystic Melting", "{3}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .with_type(CardType::Enchantment),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1)),
        ]),
    )
}
