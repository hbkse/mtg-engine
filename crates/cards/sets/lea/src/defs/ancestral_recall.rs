use crate::ids::ANCESTRAL_RECALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ancestral Recall: Target player draws three cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANCESTRAL_RECALL, "Ancestral Recall", "{U}").spell(
        vec![TargetSpec::player()],
        Effect::DrawCards {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(3),
        },
    )
}
