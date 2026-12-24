use crate::helpers::*;
use crate::ids::BLOODGHAST;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bloodghast: This creature can't block.
// This creature has haste as long as an opponent has 10 or less life.
// Landfall — Whenever a land you control enters, you may return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODGHAST,
        "Bloodghast",
        "{B}{B}",
        &["Vampire", "Spirit"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::as_long_as(
        Condition::ForAnyPlayer {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::ThatPlayer),
                n: 11,
            }))),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    ))
    // Rule 113.6k: it works from the graveyard.
    .with_ability(
        Ability::triggered_from_graveyard(
            landfall(),
            None,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may return this card from your graveyard to the battlefield."),
    )
}
