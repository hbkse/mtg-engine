use crate::helpers::*;
use crate::ids::ORDER_OF_MIDNIGHT_ALTER_FATE;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Order of Midnight: Flying
// This creature can't block.
// // Alter Fate: Return target creature card from your graveyard to your hand. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORDER_OF_MIDNIGHT_ALTER_FATE,
        "Order of Midnight",
        "{1}{B}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_adventure(
        CardDefinition::sorcery(ORDER_OF_MIDNIGHT_ALTER_FATE, "Alter Fate", "{1}{B}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
    )
}
