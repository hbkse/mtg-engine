use crate::helpers::*;
use crate::ids::SIGIL_OF_VALOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sigil of Valor: Whenever equipped creature attacks alone, it gets +1/+1 until end of turn for each other creature you control. Equip {1}
pub fn card() -> CardDefinition {
    // "+1/+1 for each other creature you control": the creatures you control
    // that aren't the equipped one (the attacker), whoever controls that one.
    let others = Amount::Aggregate {
        over: Objects::Matching(creatures_you_control().other_than(Objects::Triggering)),
        what: Aggregate::Count,
    };
    CardDefinition::equipment(SIGIL_OF_VALOR, "Sigil of Valor", "{2}", "{1}").with_ability(
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::attached()),
            vec![],
            Effect::Pump {
                what: Objects::Triggering,
                power: others.clone(),
                toughness: others,
            },
        )
        .with_text("Whenever equipped creature attacks alone, it gets +1/+1 until end of turn for each other creature you control."),
    )
}
