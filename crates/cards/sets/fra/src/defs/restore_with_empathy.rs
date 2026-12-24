use crate::helpers::*;
use crate::ids::RESTORE_WITH_EMPATHY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Restore with Empathy: Return target permanent card from your graveyard to your hand. You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESTORE_WITH_EMPATHY, "Restore with Empathy", "{2}{G}").spell(
        vec![TargetSpec::object(
            permanent_card(FilterZone::Graveyard).you_control(),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::gain_life(4),
        ]),
    )
}
