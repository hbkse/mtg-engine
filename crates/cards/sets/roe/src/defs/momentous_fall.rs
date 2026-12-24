use crate::helpers::*;
use crate::ids::MOMENTOUS_FALL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Momentous Fall: As an additional cost to cast this spell, sacrifice a creature.
// You draw cards equal to the sacrificed creature's power, then you gain life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOMENTOUS_FALL, "Momentous Fall", "{2}{G}{G}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Power,
                    },
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Toughness,
                    },
                },
            ]),
        )
}
