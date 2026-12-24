use crate::helpers::*;
use crate::ids::SMUGGLERS_COPTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Smuggler's Copter: Flying
// Whenever this Vehicle attacks or blocks, you may draw a card. If you do, discard a card.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SMUGGLERS_COPTER, "Smuggler's Copter", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_attacks(),
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![],
                may_draw_then_discard(),
            )
            .with_text("Whenever this Vehicle attacks or blocks, you may draw a card. If you do, discard a card."),
        )
        .with_ability(Ability::crew(1))
}
