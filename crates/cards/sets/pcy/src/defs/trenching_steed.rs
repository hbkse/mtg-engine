use crate::ids::TRENCHING_STEED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Trenching Steed: Sacrifice a land: This creature gets +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRENCHING_STEED,
        "Trenching Steed",
        "{3}{W}",
        &["Horse", "Rebel"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(3),
            },
        )
        .with_text("Sacrifice a land: This creature gets +0/+3 until end of turn."),
    )
}
