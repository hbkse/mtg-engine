use crate::helpers::*;
use crate::ids::HEAVYWEIGHT_DEMOLISHER;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Heavyweight Demolisher: Menace
// At the beginning of your upkeep, tap this creature unless you pay {3}.
// Unearth {6}{R}{R} ({6}{R}{R}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEAVYWEIGHT_DEMOLISHER,
        "Heavyweight Demolisher",
        "{7}",
        &["Construct"],
        8,
        6,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            // Rule 118.12.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::Tap(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, tap this creature unless you pay {3}."),
    )
    .with_ability(Ability::unearth("{6}{R}{R}"))
}
