use crate::ids::INFILTRATION_LENS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Infiltration Lens: Whenever equipped creature becomes blocked by a creature, you may draw two cards.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(INFILTRATION_LENS, "Infiltration Lens", "{1}", "{1}").with_ability(
        Ability::triggered(
            // Rule 509.3d: once for each creature blocking it.
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached(),
                each_creature: true,
                by: None,
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(2)),
            },
        )
        .with_text(
            "Whenever equipped creature becomes blocked by a creature, you may draw two cards.",
        ),
    )
}
