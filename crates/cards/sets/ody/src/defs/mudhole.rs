use crate::ids::MUDHOLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mudhole: Target player exiles all land cards from their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MUDHOLE, "Mudhole", "{2}{R}").spell(
        vec![TargetSpec::player()],
        Effect::exile(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .controlled_by_target(0)
                .with_type(CardType::Land),
        )),
    )
}
