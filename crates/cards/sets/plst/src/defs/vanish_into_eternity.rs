use crate::helpers::*;
use crate::ids::VANISH_INTO_ETERNITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Vanish into Eternity: This spell costs {3} more to cast if it targets a creature.
// Exile target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VANISH_INTO_ETERNITY, "Vanish into Eternity", "{2}{W}")
        // Rule 601.2f: determined with the chosen target.
        .with_ability(Ability::CostsMoreBy(Amount::IfElse {
            condition: Box::new(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .with_type(mtg_engine_core::card::CardType::Creature),
            }),
            then: Box::new(Amount::Fixed(3)),
            otherwise: Box::new(Amount::Fixed(0)),
        }))
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::exile(Objects::Target(0)),
        )
}
