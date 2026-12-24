use crate::helpers::*;
use crate::ids::SOSUKE_SON_OF_SESHIRO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Sosuke, Son of Seshiro: Other Snake creatures you control get +1/+0.
// Whenever a Warrior you control deals combat damage to a creature, destroy that creature at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOSUKE_SON_OF_SESHIRO, "Sosuke, Son of Seshiro", "{2}{G}{G}", &["Snake", "Warrior"], 3, 4)
.legendary()
.with_ability(Ability::anthem(creatures_you_control().subtype("Snake").other(), 1, 0))
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::permanent().subtype("Warrior").you_control(), Some(true), DamageRecipient::Creature), vec![], Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering))).with_text("Whenever a Warrior you control deals combat damage to a creature, destroy that creature at end of combat."))
}
