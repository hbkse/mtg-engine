use crate::helpers::*;
use crate::ids::CHALICE_OF_THE_VOID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Chalice of the Void: This artifact enters with X charge counters on it.
// Whenever a player casts a spell with mana value equal to the number of charge counters on this artifact, counter that spell.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHALICE_OF_THE_VOID, "Chalice of the Void", "{X}{X}")
.with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::X,
            condition: None,
        }))
.with_ability(Ability::triggered(Trigger::casts(Who::Any, ObjectFilter::spell().mana_value_amount(charge_counters())), vec![], Effect::counter(Objects::Triggering)).with_text("Whenever a player casts a spell with mana value equal to the number of charge counters on this artifact, counter that spell."))
}
