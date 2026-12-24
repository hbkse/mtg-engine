use crate::ids::OPPORTUNITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Opportunity: Target player draws four cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OPPORTUNITY, "Opportunity", "{4}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::DrawCards {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(4),
        },
    )
}
