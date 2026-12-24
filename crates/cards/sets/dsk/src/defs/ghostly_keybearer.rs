use crate::ids::GHOSTLY_KEYBEARER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ghostly Keybearer: Flying
// Whenever this creature deals combat damage to a player, unlock a locked door of up to one target Room you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOSTLY_KEYBEARER,
        "Ghostly Keybearer",
        "{3}{U}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Room").you_control()).optional()],
            // Rule 709.5f.
            Effect::unlock_door(Objects::Target(0)),
        )
        .with_text("Whenever this creature deals combat damage to a player, unlock a locked door of up to one target Room you control."),
    )
}
