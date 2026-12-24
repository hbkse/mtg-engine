use crate::helpers::*;
use crate::ids::REGENESIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Regenesis: Return up to two target permanent cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REGENESIS, "Regenesis", "{3}{G}{G}").spell(
        vec![
            TargetSpec::object(permanent_card(FilterZone::Graveyard).you_own())
                .up_to(Amount::Fixed(2)),
        ],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
