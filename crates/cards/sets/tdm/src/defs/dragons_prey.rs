use crate::ids::DRAGONS_PREY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Dragon's Prey: This spell costs {2} more to cast if it targets a Dragon.
// Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRAGONS_PREY, "Dragon's Prey", "{2}{B}")
        // Rule 601.2f: determined with the chosen target.
        .with_ability(Ability::CostsMoreBy(Amount::IfElse {
            condition: Box::new(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Dragon"),
            }),
            then: Box::new(Amount::Fixed(2)),
            otherwise: Box::new(Amount::Fixed(0)),
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
