use crate::ids::PULSE_OF_MURASA;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pulse of Murasa: Return target creature or land card from a graveyard to its owner's hand. You gain 6 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PULSE_OF_MURASA, "Pulse of Murasa", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().any_type(&[CardType::Creature, CardType::Land]),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::gain_life(6),
        ]),
    )
}
