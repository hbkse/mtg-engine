use crate::ids::GLIMPSE_THE_UNTHINKABLE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Glimpse the Unthinkable: Target player mills ten cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLIMPSE_THE_UNTHINKABLE, "Glimpse the Unthinkable", "{U}{B}").spell(
        vec![TargetSpec::player()],
        Effect::Mill {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(10),
        },
    )
}
