use crate::ids::REFURBISH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Refurbish: Return target artifact card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REFURBISH, "Refurbish", "{3}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Artifact),
        )],
        Effect::put_onto_battlefield(Objects::Target(0)),
    )
}
