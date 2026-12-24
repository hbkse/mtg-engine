use crate::helpers::*;
use crate::ids::CHROMIUM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Chromium: Flying
// Rampage 2
// At the beginning of your upkeep, sacrifice Chromium unless you pay {W}{U}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHROMIUM,
        "Chromium",
        "{2}{W}{W}{U}{U}{B}{B}",
        &["Elder", "Dragon"],
        7,
        7,
    )
    .legendary()
    .with_ability(Ability::rampage(2))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{W}{U}{B}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice Chromium unless you pay {W}{U}{B}."),
    )
}
