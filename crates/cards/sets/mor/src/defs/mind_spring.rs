use crate::ids::MIND_SPRING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Mind Spring: Draw X cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_SPRING, "Mind Spring", "{X}{U}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::X,
        },
    )
}
