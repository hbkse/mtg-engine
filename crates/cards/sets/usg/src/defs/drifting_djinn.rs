use crate::helpers::*;
use crate::ids::DRIFTING_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Drifting Djinn: Flying
// At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRIFTING_DJINN,
        "Drifting Djinn",
        "{4}{U}{U}",
        &["Djinn"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{U}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}.",
        ),
    )
    .with_ability(Ability::cycling("{2}"))
}
