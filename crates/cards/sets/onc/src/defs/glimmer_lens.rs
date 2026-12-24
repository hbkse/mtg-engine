use crate::helpers::*;
use crate::ids::GLIMMER_LENS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Glimmer Lens: For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)
// Whenever equipped creature and at least one other creature attack, draw a card.
// Equip {1}{W}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GLIMMER_LENS, "Glimmer Lens", "{1}{W}", "{1}{W}")
        .with_ability(for_mirrodin())
        .with_ability(
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::attacks(ObjectFilter::attached())),
                    condition: control_at_least(ObjectFilter::creature().attacking(), 2),
                },
                vec![],
                Effect::draw(1),
            )
            .with_text(
                "Whenever equipped creature and at least one other creature attack, draw a card.",
            ),
        )
}
