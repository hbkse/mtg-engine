use crate::helpers::*;
use crate::ids::PAINTERS_STUDIO_DEFACED_GALLERY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, PlayUntil};
use mtg_engine_core::target::ObjectFilter;

// Painter's Studio // Defaced Gallery
// Painter's Studio: When you unlock this door, exile the top two cards of your library. You may play them until the end of your next turn.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Defaced Gallery: Whenever you attack, attacking creatures you control get +1/+0 until end of turn.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = PAINTERS_STUDIO_DEFACED_GALLERY;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Painter's Studio", "{2}{R}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    may_play_top(2, None, PlayUntil::EndOfYourNextTurn),
                )
                .with_text("When you unlock this door, exile the top two cards of your library. You may play them until the end of your next turn."),
            ),
        CardDefinition::enchantment(id, "Defaced Gallery", "{1}{R}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::attack(Who::You, 1),
                    vec![],
                    pump_all(
                        ObjectFilter::creature().you_control().attacking(),
                        Amount::Fixed(1),
                    ),
                )
                .with_text("Whenever you attack, attacking creatures you control get +1/+0 until end of turn."),
            ),
    )
}
