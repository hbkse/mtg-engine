use crate::helpers::*;
use crate::ids::VAPOROUS_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Vaporous Djinn: Flying
// At the beginning of your upkeep, this creature phases out unless you pay {U}{U}. (While it's phased out, it's treated as though it doesn't exist. It phases in before you untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAPOROUS_DJINN,
        "Vaporous Djinn",
        "{2}{U}{U}",
        &["Djinn"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{U}{U}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::phase_out(Objects::This))),
            },
        )
        .with_text(
            "At the beginning of your upkeep, this creature phases out unless you pay {U}{U}.",
        ),
    )
}
