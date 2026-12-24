use crate::helpers::*;
use crate::ids::ORDER_OF_YAWGMOTH;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Order of Yawgmoth: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Whenever this creature deals damage to a player, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORDER_OF_YAWGMOTH,
        "Order of Yawgmoth",
        "{2}{B}{B}",
        &["Phyrexian", "Zombie", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text("Whenever this creature deals damage to a player, that player discards a card."),
    )
}
