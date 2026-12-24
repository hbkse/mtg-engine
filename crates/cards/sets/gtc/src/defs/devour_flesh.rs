use crate::ids::DEVOUR_FLESH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Devour Flesh: Target player sacrifices a creature of their choice, then gains life equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEVOUR_FLESH, "Devour Flesh", "{1}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            // Its toughness as it last existed on the battlefield.
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::at_least_zero(Amount::Quantity {
                    of: Objects::named("sacrificed"),
                    what: Quantity::Toughness,
                }),
            },
        ]),
    )
}
