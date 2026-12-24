use crate::helpers::*;
use crate::ids::PURESTEEL_PALADIN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Puresteel Paladin: Whenever an Equipment you control enters, you may draw a card.
// Metalcraft — Equipment you control have equip {0} as long as you control three or more artifacts.
pub fn card() -> CardDefinition {
    let equipment = || ObjectFilter::permanent().subtype("Equipment").you_control();
    CardDefinition::creature(
        PURESTEEL_PALADIN,
        "Puresteel Paladin",
        "{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(equipment()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever an Equipment you control enters, you may draw a card."),
    )
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::GrantAbility {
            filter: equipment(),
            ability: Box::new(Ability::equip("{0}")),
        },
    ))
}
