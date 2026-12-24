use crate::helpers::*;
use crate::ids::IMPERIAL_COSMOGRAPHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Imperial Cosmographer: Vigilance
// Whenever another creature you control leaves the battlefield without dying, put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IMPERIAL_COSMOGRAPHER, "Imperial Cosmographer", "{2}{U}", &["Kree", "Scientist"], 2, 3)
.with_keywords(&[Keyword::Vigilance])
.with_ability(Ability::triggered(
    Trigger::leaves_battlefield_without_dying(creatures_you_control().other()),
    vec![],
    Effect::plus_one_counters_on_self(2),
).with_text("Whenever another creature you control leaves the battlefield without dying, put two +1/+1 counters on this creature."))
}
