use crate::ids::TRIBUTE_TO_HUNGER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tribute to Hunger: Target opponent sacrifices a creature of their choice. You gain life equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRIBUTE_TO_HUNGER, "Tribute to Hunger", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: mtg_engine_core::effect::Amount::Fixed(1),
            }
            .named("sacrificed"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::named("sacrificed"),
                    what: Quantity::Toughness,
                },
            },
        ]),
    )
}
