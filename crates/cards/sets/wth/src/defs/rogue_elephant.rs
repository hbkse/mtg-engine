use crate::ids::ROGUE_ELEPHANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Rogue Elephant: When this creature enters, sacrifice it unless you sacrifice a Forest.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROGUE_ELEPHANT, "Rogue Elephant", "{G}", &["Elephant"], 3, 3)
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
