use crate::helpers::*;
use crate::ids::CULT_CONSCRIPT;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};

// Cult Conscript: This creature enters tapped.
// {1}{B}: Return this card from your graveyard to the battlefield. Activate only if a non-Skeleton creature died under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CULT_CONSCRIPT,
        "Cult Conscript",
        "{B}",
        &["Skeleton", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::enters_tapped())
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            condition: Some(Condition::Happened {
                event: EventFilter::dies(creatures_you_control().not_subtype("Skeleton")),
                window: Window::ThisTurn,
            }),
            ..ActivatedAbility::new(
                vec![mana("{1}{B}")],
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
        })
        .with_text("{1}{B}: Return this card from your graveyard to the battlefield. Activate only if a non-Skeleton creature died under your control this turn."),
    )
}
