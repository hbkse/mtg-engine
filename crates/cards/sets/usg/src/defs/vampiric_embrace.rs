use crate::helpers::*;
use crate::ids::VAMPIRIC_EMBRACE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Vampiric Embrace: Enchant creature
// Enchanted creature gets +2/+2 and has flying.
// Whenever a creature dealt damage by enchanted creature this turn dies, put a +1/+1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(VAMPIRIC_EMBRACE, "Vampiric Embrace", "{2}{B}{B}", ObjectFilter::creature())
.with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2)).with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::creature().events_this_turn(EventFilter::new(EventKind::DamageDealt).source(ObjectFilter::attached()), EventRole::Object)), vec![], plus_one_counter(Objects::Attached)).with_text("Whenever a creature dealt damage by enchanted creature this turn dies, put a +1/+1 counter on that creature."))
}
