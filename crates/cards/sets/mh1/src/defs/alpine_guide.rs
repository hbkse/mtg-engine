use crate::helpers::*;
use crate::ids::ALPINE_GUIDE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Alpine Guide: When this creature enters, you may search your library for a Mountain card, put that card onto the battlefield tapped, then shuffle.
// This creature attacks each combat if able.
// When this creature leaves the battlefield, sacrifice a Mountain.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALPINE_GUIDE,
        "Alpine Guide",
        "{2}{R}",
        &["Human", "Scout"],
        3,
        3,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().subtype("Mountain"),
                1,
                CardDestination::BattlefieldTapped,
            )),
        })
        .with_text("When this creature enters, you may search your library for a Mountain card, put that card onto the battlefield tapped, then shuffle."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().subtype("Mountain"),
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature leaves the battlefield, sacrifice a Mountain."),
    )
}
