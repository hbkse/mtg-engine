use crate::helpers::*;
use crate::ids::JESKAI_ASCENDANCY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Jeskai Ascendancy: Whenever you cast a noncreature spell, creatures you control get +1/+1 until end of turn. Untap those creatures.
// Whenever you cast a noncreature spell, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(JESKAI_ASCENDANCY, "Jeskai Ascendancy", "{U}{R}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, noncreature_spell()),
                vec![],
                Effect::seq(vec![
                    pump_team(1, 1),
                    // Rule 611.2c: "those creatures", fixed as it resolves.
                    Effect::Untap(Objects::Matching(creatures_you_control())),
                ]),
            )
            .with_text("Whenever you cast a noncreature spell, creatures you control get +1/+1 until end of turn. Untap those creatures."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, noncreature_spell()),
                vec![],
                may_draw_then_discard(),
            )
            .with_text("Whenever you cast a noncreature spell, you may draw a card. If you do, discard a card."),
        )
}
