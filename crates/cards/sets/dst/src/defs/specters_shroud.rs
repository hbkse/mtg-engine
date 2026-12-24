use crate::helpers::*;
use crate::ids::SPECTERS_SHROUD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Specter's Shroud: Equipped creature gets +1/+0.
// Whenever equipped creature deals combat damage to a player, that player discards a card.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPECTERS_SHROUD, "Specter's Shroud", "{2}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{1}"))
.with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
.with_ability(Ability::triggered(Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ), vec![], discard_for(1, PlayerRef::Triggering)).with_text("Whenever equipped creature deals combat damage to a player, that player discards a card."))
}
