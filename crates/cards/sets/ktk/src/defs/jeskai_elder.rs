use crate::helpers::*;
use crate::ids::JESKAI_ELDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Jeskai Elder: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JESKAI_ELDER, "Jeskai Elder", "{1}{U}", &["Human", "Monk"], 1, 2)
        .with_ability(Ability::prowess())
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                may_draw_then_discard(),
            )
            .with_text("Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card."),
        )
}
