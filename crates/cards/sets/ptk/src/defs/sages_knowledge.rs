use crate::ids::SAGES_KNOWLEDGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sage's Knowledge: Return target sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAGES_KNOWLEDGE, "Sage's Knowledge", "{2}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Sorcery)
                .you_control(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
