use crate::ids::ARGIVIAN_RESTORATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Argivian Restoration: Return target artifact card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARGIVIAN_RESTORATION, "Argivian Restoration", "{2}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Artifact),
        )],
        Effect::put_onto_battlefield(Objects::Target(0)),
    )
}
