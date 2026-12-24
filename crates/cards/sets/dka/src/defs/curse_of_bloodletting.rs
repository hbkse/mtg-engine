use crate::ids::CURSE_OF_BLOODLETTING;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Curse of Bloodletting: Enchant player
// If a source would deal damage to enchanted player, it deals double that damage to that player instead.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_BLOODLETTING,
        "Curse of Bloodletting",
        "{3}{R}{R}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    // Rules 614.1a / 303.4e: damage to the player it's attached to.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_dealt(
            ObjectFilter::in_zone(FilterZone::Any),
            None,
            Some(Who::EnchantedPlayer),
        ),
        instead: Instead::Double,
    }))
}
