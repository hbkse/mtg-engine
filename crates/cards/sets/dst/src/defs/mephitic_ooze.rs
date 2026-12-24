use crate::helpers::*;
use crate::ids::MEPHITIC_OOZE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Mephitic Ooze: This creature gets +1/+0 for each artifact you control.
// Whenever this creature deals combat damage to a creature, destroy that creature. The creature can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MEPHITIC_OOZE, "Mephitic Ooze", "{4}{B}", &["Ooze"], 0, 5)
.with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: artifacts_you_control(),
        toughness: Amount::Fixed(0),
    }))
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), Some(true), DamageRecipient::Creature), vec![], Effect::destroy_no_regeneration(Objects::Triggering)).with_text("Whenever this creature deals combat damage to a creature, destroy that creature. The creature can't be regenerated."))
}
