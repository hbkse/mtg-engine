use crate::ids::ROGUES_GLOVES;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Rogue's Gloves: Whenever equipped creature deals combat damage to a player, you may draw a card.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ROGUES_GLOVES, "Rogue's Gloves", "{2}", "{2}").with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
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
