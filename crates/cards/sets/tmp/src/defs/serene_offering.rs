use crate::ids::SERENE_OFFERING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Serene Offering: Destroy target enchantment. You gain life equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SERENE_OFFERING, "Serene Offering", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            },
        ]),
    )
}
