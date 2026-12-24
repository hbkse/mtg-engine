use crate::helpers::*;
use crate::ids::ROAR_OF_JUKAI;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Roar of Jukai: If you control a Forest, each blocked creature gets +2/+2 until end of turn.
// Splice onto Arcane—An opponent gains 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROAR_OF_JUKAI, "Roar of Jukai", "{2}{G}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::If {
                condition: one_exists(ObjectFilter::permanent().subtype("Forest").you_control()),
                then: Box::new(Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().with(Predicate::Blocked)),
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                }),
                otherwise: None,
            },
        )
        .with_ability(Ability::splice_onto_arcane_with(vec![
            Cost::OpponentGainsLife(5),
        ]))
}
