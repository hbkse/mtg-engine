use crate::ids::MINDSLICER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Mindslicer: When this creature dies, each player discards their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINDSLICER, "Mindslicer", "{2}{B}{B}", &["Horror"], 4, 3).with_ability(
        Ability::when_dies(Effect::Discard {
            player: PlayerRef::EachPlayer,
            count: None,
        })
        .with_text("When this creature dies, each player discards their hand."),
    )
}
