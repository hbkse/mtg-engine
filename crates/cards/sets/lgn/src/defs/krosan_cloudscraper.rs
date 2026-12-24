use crate::helpers::*;
use crate::ids::KROSAN_CLOUDSCRAPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Krosan Cloudscraper: At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.
// Morph {7}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROSAN_CLOUDSCRAPER,
        "Krosan Cloudscraper",
        "{7}{G}{G}{G}",
        &["Beast", "Mutant"],
        13,
        13,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}{G}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.",
        ),
    )
    .with_ability(Ability::morph("{7}{G}{G}"))
}
