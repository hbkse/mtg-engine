use crate::helpers::*;
use crate::ids::SPARRING_GOLEM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sparring Golem: Whenever this creature becomes blocked, it gets +1/+1 until end of turn for each creature blocking it.
pub fn card() -> CardDefinition {
    let blockers = || count(ObjectFilter::creature().in_combat_with_source());
    CardDefinition::creature(SPARRING_GOLEM, "Sparring Golem", "{3}", &["Golem"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: blockers(),
                    toughness: blockers(),
                },
            )
            .with_text("Whenever this creature becomes blocked, it gets +1/+1 until end of turn for each creature blocking it."),
        )
}
