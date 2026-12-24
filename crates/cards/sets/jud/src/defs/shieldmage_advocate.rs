use crate::helpers::*;
use crate::ids::SHIELDMAGE_ADVOCATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Shieldmage Advocate: {T}: Return target card from an opponent's graveyard to their hand. Prevent all damage that would be dealt to any target this turn by a source of your choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIELDMAGE_ADVOCATE, "Shieldmage Advocate", "{2}{W}", &["Human", "Cleric"], 1, 3)
    .with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().opponent_controls()), TargetSpec::any_target().separate_word()], Effect::seq(vec![return_opponents_targeted_cards(), DamageShield::to(DamageTo::Target(1)).from_chosen_source(ObjectFilter::in_zone(FilterZone::Any))])).with_text("{T}: Return target card from an opponent's graveyard to their hand. Prevent all damage that would be dealt to any target this turn by a source of your choice."))
}
