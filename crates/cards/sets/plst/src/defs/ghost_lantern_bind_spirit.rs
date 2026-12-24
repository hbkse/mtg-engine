use crate::helpers::*;
use crate::ids::GHOST_LANTERN_BIND_SPIRIT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ghost Lantern: Whenever a creature you control dies, put a +1/+1 counter on equipped creature.
// Equip {1}
// // Bind Spirit: Return target creature card from your graveyard to your hand. (Then exile this card. You may cast the artifact later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GHOST_LANTERN_BIND_SPIRIT, "Ghost Lantern", "{B}", "{1}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control()),
                vec![],
                plus_one(Objects::Attached, 1),
            )
            .with_text(
                "Whenever a creature you control dies, put a +1/+1 counter on equipped creature.",
            ),
        )
        .with_adventure(
            CardDefinition::instant(GHOST_LANTERN_BIND_SPIRIT, "Bind Spirit", "{1}{B}")
                .with_subtypes(&["Adventure"])
                .spell(
                    vec![TargetSpec::object(creature_card_in_your_graveyard())],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
        )
}
