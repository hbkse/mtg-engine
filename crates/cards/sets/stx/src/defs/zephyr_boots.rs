use crate::helpers::*;
use crate::ids::ZEPHYR_BOOTS;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Zephyr Boots: Equipped creature has flying.
// Whenever equipped creature deals combat damage to a player, draw a card, then discard a card.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ZEPHYR_BOOTS, "Zephyr Boots", "{1}", "{2}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                loot(),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, draw a card, then discard a card."),
        )
}
