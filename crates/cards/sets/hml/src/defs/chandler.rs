use crate::helpers::*;
use crate::ids::CHANDLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Chandler: {R}{R}{R}, {T}: Destroy target artifact creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHANDLER, "Chandler", "{4}{R}", &["Human", "Rogue"], 3, 3)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{R}{R}{R}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{R}{R}{R}, {T}: Destroy target artifact creature."),
        )
}
