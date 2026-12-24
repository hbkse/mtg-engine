use crate::helpers::*;
use crate::ids::STONE_TONGUE_BASILISK;
use mtg_engine_core::ability::{Ability, DamageRecipient, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Stone-Tongue Basilisk: Whenever this creature deals combat damage to a creature, destroy that creature at end of combat.
// Threshold — As long as there are seven or more cards in your graveyard, all creatures able to block this creature do so.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STONE_TONGUE_BASILISK, "Stone-Tongue Basilisk", "{4}{G}{G}{G}", &["Basilisk"], 4, 5)
    .with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), Some(true), DamageRecipient::Creature), vec![], Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering))).with_text("Whenever this creature deals combat damage to a creature, destroy that creature at end of combat."))
    .with_ability(Ability::as_long_as(threshold(), StaticAbility::Restriction { filter: ObjectFilter::attached_self(), restriction: Restriction::AllAbleToBlockDoSo }))
}
