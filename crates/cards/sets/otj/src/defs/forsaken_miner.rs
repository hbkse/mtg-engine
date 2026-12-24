use crate::helpers::*;
use crate::ids::FORSAKEN_MINER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Forsaken Miner: This creature can't block.
// Whenever you commit a crime, you may pay {B}. If you do, return this card from your graveyard to the battlefield. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORSAKEN_MINER,
        "Forsaken Miner",
        "{B}",
        &["Skeleton", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        // Rules 700.13 / 113.6k: it works from the graveyard.
        Ability::triggered_from_graveyard(
            Trigger::commits_crime(Who::You),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever you commit a crime, you may pay {B}. If you do, return this card from your graveyard to the battlefield."),
    )
}
