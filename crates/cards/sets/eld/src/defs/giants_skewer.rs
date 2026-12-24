use crate::helpers::*;
use crate::ids::GIANTS_SKEWER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Giant's Skewer: Equipped creature gets +2/+1.
// Whenever equipped creature deals combat damage to a creature, create a Food token.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GIANTS_SKEWER, "Giant's Skewer", "{1}{B}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Creature,
                ),
                vec![],
                Effect::create_tokens(token("eld", token_ids::FOOD), 1),
            )
            .with_text("Whenever equipped creature deals combat damage to a creature, create a Food token."),
        )
}
