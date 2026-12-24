use crate::ids::DUNE_DRIFTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Dune Drifter: When this Vehicle enters, return target artifact or creature card with mana value X or less from your graveyard to the battlefield.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DUNE_DRIFTER, "Dune Drifter", "{X}{W}{B}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::in_zone(FilterZone::Graveyard)
                        .any_type(&[CardType::Artifact, CardType::Creature])
                        .you_own()
                        .max_mana_value_amount(Amount::X),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("When this Vehicle enters, return target artifact or creature card with mana value X or less from your graveyard to the battlefield."),
        )
        .with_ability(Ability::crew(2))
}
