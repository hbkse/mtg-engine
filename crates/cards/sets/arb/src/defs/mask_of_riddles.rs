use crate::ids::MASK_OF_RIDDLES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mask of Riddles: Equipped creature has fear. (It can't be blocked except by artifact creatures and/or black creatures.)
// Whenever equipped creature deals combat damage to a player, you may draw a card.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MASK_OF_RIDDLES, "Mask of Riddles", "{U}{B}", "{2}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Fear))
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    mtg_engine_core::ability::DamageRecipient::Player(
                        mtg_engine_core::ability::Who::Any,
                    ),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            )
            .with_text(
                "Whenever equipped creature deals combat damage to a player, you may draw a card.",
            ),
        )
}
