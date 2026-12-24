use crate::ids::OVERFLOWING_INSIGHT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Overflowing Insight: Target player draws seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OVERFLOWING_INSIGHT, "Overflowing Insight", "{4}{U}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::DrawCards {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(7),
        },
    )
}
