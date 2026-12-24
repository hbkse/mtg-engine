use crate::ids::PRIMEVAL_FORCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Primeval Force: When this creature enters, sacrifice it unless you sacrifice three Forests.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMEVAL_FORCE,
        "Primeval Force",
        "{2}{G}{G}{G}",
        &["Elemental"],
        8,
        8,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::SacrificeSeveral {
                    filter: ObjectFilter::permanent().subtype("Forest"),
                    count: 3,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("When this creature enters, sacrifice it unless you sacrifice three Forests."),
    )
}
