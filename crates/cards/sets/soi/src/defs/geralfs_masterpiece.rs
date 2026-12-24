use crate::helpers::*;
use crate::ids::GERALFS_MASTERPIECE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Geralf's Masterpiece: Flying
// This creature gets -1/-1 for each card in your hand.
// {3}{U}, Discard three cards: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    let per_card = || {
        Amount::Scaled(
            Box::new(count(ObjectFilter::card_in_hand().you_control())),
            -1,
        )
    };
    CardDefinition::creature(
        GERALFS_MASTERPIECE,
        "Geralf's Masterpiece",
        "{3}{U}{U}",
        &["Zombie", "Horror"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: per_card(),
        toughness: per_card(),
    }))
    .with_ability(graveyard_ability(
        vec![
            mana("{3}{U}"),
            Cost::DiscardCard,
            Cost::DiscardCard,
            Cost::DiscardCard,
        ],
        Effect::PutOntoBattlefield {
            what: Objects::This,
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: true,
            counters: vec![],
        },
        None,
        "{3}{U}, Discard three cards: Return this card from your graveyard to the battlefield tapped.",
    ))
}
