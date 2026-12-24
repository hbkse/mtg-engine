use crate::helpers::*;
use crate::ids::SKELETON_KEY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Skeleton Key: Equipped creature has skulk. (It can't be blocked by creatures with greater power.)
// Whenever equipped creature deals combat damage to a player, you may draw a card. If you do, discard a card.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SKELETON_KEY, "Skeleton Key", "{1}", "{2}")
        .with_ability(Ability::Static(
            mtg_engine_core::ability::StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::skulk()),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                may_draw_then_discard(),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, you may draw a card. If you do, discard a card."),
        )
}
