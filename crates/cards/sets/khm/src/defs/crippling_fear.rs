use crate::ids::CRIPPLING_FEAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, SourceRelation};

// Crippling Fear: Choose a creature type. Creatures that aren't of the chosen type get -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRIPPLING_FEAR, "Crippling Fear", "{2}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().with(Predicate::Not(Box::new(
                    Predicate::Source(SourceRelation::ChosenType),
                )))),
                power: Amount::Fixed(-3),
                toughness: Amount::Fixed(-3),
            },
        ]),
    )
}
