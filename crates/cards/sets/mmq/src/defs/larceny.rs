use crate::helpers::*;
use crate::ids::LARCENY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Larceny: Whenever a creature you control deals combat damage to a player, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LARCENY, "Larceny", "{3}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text("Whenever a creature you control deals combat damage to a player, that player discards a card."),
    )
}
