use crate::ids::AGENTS_OF_S_H_I_E_L_D;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Agents of S.H.I.E.L.D.: Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENTS_OF_S_H_I_E_L_D,
        "Agents of S.H.I.E.L.D.",
        "{2}{W}",
        &["Human", "Spy", "Hero"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::creature().you_control()),
            vec![],
            Effect::Pump {
                what: Objects::Triggering,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn."),
    )
}
