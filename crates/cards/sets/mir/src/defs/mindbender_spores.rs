use crate::helpers::*;
use crate::ids::MINDBENDER_SPORES;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mindbender Spores: Defender (This creature can't attack.)
// Flying
// Whenever this creature blocks a creature, put four fungus counters on that creature. The creature gains "This creature doesn't untap during your untap step if it has a fungus counter on it" and "At the beginning of your upkeep, remove a fungus counter from this creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINDBENDER_SPORES, "Mindbender Spores", "{2}{G}", &["Fungus","Wall"], 0, 1).with_keywords(&[Keyword::Defender,Keyword::Flying]).with_ability(Ability::triggered(Trigger::Blocks{what: ObjectFilter::attached_self(), each_creature: true, blocked: None},vec![],Effect::seq(vec![Effect::PutCounters{on: Objects::Triggering, counter: named("fungus"), count: Amount::Fixed(4)},Effect::Continuous{what: Objects::Triggering, until_end_of_turn: false, kind: ContinuousEffectKind::Characteristics(CharacteristicChanges{add_abilities: vec![
   self_static(Condition::Matches{what: Objects::Matching(ObjectFilter::attached_self()), filter: ObjectFilter::in_zone(FilterZone::Any).with_counter(named("fungus"))}, StaticAbility::Restriction{filter: ObjectFilter::attached_self(), restriction: Restriction::DoesntUntap}),
   Ability::triggered(Trigger::your_upkeep(), vec![], Effect::RemoveCounters{from: Objects::This, counter: named("fungus"), count: Amount::Fixed(1)}).with_text("At the beginning of your upkeep, remove a fungus counter from this creature."),
 ], ..Default::default()})}])).with_text("Whenever this creature blocks a creature, put four fungus counters on that creature. The creature gains \"This creature doesn't untap during your untap step if it has a fungus counter on it\" and \"At the beginning of your upkeep, remove a fungus counter from this creature.\""))
}
