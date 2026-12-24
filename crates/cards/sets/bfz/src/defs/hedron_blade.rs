use crate::ids::HEDRON_BLADE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Hedron Blade: Equipped creature gets +1/+1.
// Whenever equipped creature becomes blocked by one or more colorless creatures, it gains deathtouch until end of turn.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HEDRON_BLADE, "Hedron Blade", "{1}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached(),
                    each_creature: false,
                    by: Some(ObjectFilter::creature().with(Predicate::ColorCount {
                        min: None,
                        max: Some(0),
                    })),
                },
                vec![],
                Effect::gain_keyword(Objects::Triggering, Keyword::Deathtouch),
            )
            .with_text("Whenever equipped creature becomes blocked by one or more colorless creatures, it gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it.)"),
        )
}
