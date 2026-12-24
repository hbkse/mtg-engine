use crate::helpers::*;
use crate::ids::PALLADIA_MORS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Palladia-Mors: Flying, trample
// At the beginning of your upkeep, sacrifice Palladia-Mors unless you pay {R}{G}{W}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PALLADIA_MORS,
        "Palladia-Mors",
        "{2}{R}{R}{G}{G}{W}{W}",
        &["Elder", "Dragon"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{R}{G}{W}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice Palladia-Mors unless you pay {R}{G}{W}.",
        ),
    )
}
