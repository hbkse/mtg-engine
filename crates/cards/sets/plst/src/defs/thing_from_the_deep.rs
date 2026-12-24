use crate::ids::THING_FROM_THE_DEEP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Thing from the Deep: Whenever this creature attacks, sacrifice it unless you sacrifice an Island.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THING_FROM_THE_DEEP,
        "Thing from the Deep",
        "{6}{U}{U}{U}",
        &["Leviathan"],
        9,
        9,
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent().subtype("Island"),
            },
            then: None,
            otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                ObjectFilter::attached_self(),
            )))),
        })
        .with_text("Whenever this creature attacks, sacrifice it unless you sacrifice an Island."),
    )
}
