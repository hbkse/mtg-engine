use crate::helpers::*;
use crate::ids::SUICIDAL_CHARGE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Suicidal Charge: Sacrifice this enchantment: Creatures your opponents control get -1/-1 until end of turn. Those creatures attack this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SUICIDAL_CHARGE, "Suicidal Charge", "{3}{B}{R}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                // "Those creatures": the ones there as it resolves (ruling).
                Effect::Call {
                    name: "those".into(),
                    what: Objects::Matching(opponents_creatures()),
                },
                Effect::Pump {
                    what: Objects::named("those"),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(-1),
                },
                Effect::restrict(
                    Objects::named("those"),
                    Restriction::attacks_this_turn_if_able(),
                ),
            ]),
        )
        .with_text("Sacrifice this enchantment: Creatures your opponents control get -1/-1 until end of turn. Those creatures attack this turn if able."),
    )
}
