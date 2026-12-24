use crate::ids::ILLUMINATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Illumination: Counter target artifact or enchantment spell. Its controller gains life equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ILLUMINATION, "Illumination", "{W}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Artifact, CardType::Enchantment]),
        )],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::GainLife {
                player: PlayerRef::ControllerOfTarget(0),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            },
        ]),
    )
}
