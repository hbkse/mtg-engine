use crate::helpers::*;
use crate::ids::STROKE_OF_GENIUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Stroke of Genius: Target player draws X cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STROKE_OF_GENIUS, "Stroke of Genius", "{X}{2}{U}").spell(
        vec![TargetSpec::player()],
        Effect::DrawCards {
            player: PlayerRef::Target(0),
            count: Amount::X,
        },
    )
}
