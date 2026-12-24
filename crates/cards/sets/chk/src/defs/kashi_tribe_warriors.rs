use crate::helpers::*;
use crate::ids::KASHI_TRIBE_WARRIORS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kashi-Tribe Warriors: Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KASHI_TRIBE_WARRIORS, "Kashi-Tribe Warriors", "{3}{G}{G}", &["Snake", "Warrior"], 2, 4)
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), Some(true), DamageRecipient::Creature), vec![], tap_and_hold_down()).with_text("Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap during its controller's next untap step."))
}
