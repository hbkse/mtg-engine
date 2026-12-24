use crate::helpers::*;
use crate::ids::PATCHWORK_BEASTIE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Patchwork Beastie: Delirium — This creature can't attack or block unless there are four or more card types among cards in your graveyard.
// At the beginning of your upkeep, you may mill a card. (You may put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATCHWORK_BEASTIE,
        "Patchwork Beastie",
        "{G}",
        &["Beast"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        Condition::Not(Box::new(delirium())),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }),
            },
        )
        .with_text("At the beginning of your upkeep, you may mill a card."),
    )
}
