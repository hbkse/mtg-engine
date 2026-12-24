use crate::ids::SALVATION_ENGINE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Salvation Engine: Other artifact creatures you control get +2/+2.
// Whenever this Vehicle attacks, return up to one target artifact card from your graveyard to the battlefield.
// Crew 6
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SALVATION_ENGINE, "Salvation Engine", "{4}{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 10)
        .with_ability(Ability::anthem(
            ObjectFilter::creature()
                .with(Predicate::Type(vec![CardType::Artifact]))
                .you_control()
                .other(),
            2,
            2,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Artifact)
                        .you_own(),
                )
                .optional()],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("Whenever this Vehicle attacks, return up to one target artifact card from your graveyard to the battlefield."),
        )
        .with_ability(Ability::crew(6))
}
