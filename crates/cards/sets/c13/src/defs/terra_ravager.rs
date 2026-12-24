use crate::helpers::*;
use crate::ids::TERRA_RAVAGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Terra Ravager: Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of lands defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRA_RAVAGER,
        "Terra Ravager",
        "{2}{R}{R}",
        &["Elemental", "Beast"],
        0,
        4,
    )
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .controlled_by(ControllerFilter::DefendingPlayer),
            ),
            toughness: Amount::Fixed(0),
        })
        .with_text("Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of lands defending player controls."),
    )
}
