use crate::ids::INSPIRATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Inspiration: Target player draws two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INSPIRATION, "Inspiration", "{3}{U}").spell(
        vec![TargetSpec::player()],
        Effect::DrawCards {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(2),
        },
    )
}
