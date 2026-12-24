use crate::ids::PLANT_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Plant Elemental: When this creature enters, sacrifice it unless you sacrifice a Forest.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLANT_ELEMENTAL,
        "Plant Elemental",
        "{1}{G}",
        &["Plant", "Elemental"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().subtype("Forest"),
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                    ObjectFilter::attached_self(),
                )))),
            },
        )
        .with_text("When this creature enters, sacrifice it unless you sacrifice a Forest."),
    )
}
