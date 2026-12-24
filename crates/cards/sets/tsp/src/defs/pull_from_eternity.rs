use crate::ids::PULL_FROM_ETERNITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pull from Eternity: Put target face-up exiled card into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PULL_FROM_ETERNITY, "Pull from Eternity", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_exile().face_down(false),
        )],
        Effect::PutIntoGraveyard(Objects::Target(0)),
    )
}
