use crate::ids::RITUAL_OF_RESTORATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Ritual of Restoration: Return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RITUAL_OF_RESTORATION, "Ritual of Restoration", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Artifact)
                .you_control(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
