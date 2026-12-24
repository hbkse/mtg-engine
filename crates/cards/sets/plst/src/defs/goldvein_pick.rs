use crate::helpers::*;
use crate::ids::GOLDVEIN_PICK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Goldvein Pick: Equipped creature gets +1/+1. Whenever equipped creature deals combat damage to a player, create a Treasure token. Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GOLDVEIN_PICK, "Goldvein Pick", "{2}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::triggered(
            Trigger::deals_damage(ObjectFilter::attached(), Some(true), DamageRecipient::Player(Who::Any)),
            vec![],
            Effect::create_tokens(token("fdn", token_ids::TREASURE), 1),
        ).with_text("Whenever equipped creature deals combat damage to a player, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"))
}
