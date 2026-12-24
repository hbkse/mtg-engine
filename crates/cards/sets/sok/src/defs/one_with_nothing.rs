use crate::ids::ONE_WITH_NOTHING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// One with Nothing: Discard your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ONE_WITH_NOTHING, "One with Nothing", "{B}").spell(
        vec![],
        Effect::Discard {
            player: PlayerRef::Controller,
            count: None,
        },
    )
}
