use crate::helpers::*;
use crate::ids::BLOODFORGED_BATTLE_AXE;
use mtg_engine_core::ability::{Ability, CopyExceptions, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Bloodforged Battle-Axe: Equipped creature gets +2/+0.
// Whenever equipped creature deals combat damage to a player, create a token that's a copy of this Equipment.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BLOODFORGED_BATTLE_AXE, "Bloodforged Battle-Axe", "{1}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                token_copy(Objects::This, CopyExceptions::default()),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, create a token that's a copy of this Equipment."),
        )
}
