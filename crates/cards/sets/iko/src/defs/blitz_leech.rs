use crate::helpers::*;
use crate::ids::BLITZ_LEECH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blitz Leech: Flash
// When this creature enters, target creature an opponent controls gets -2/-2 until end of turn. Remove all counters from that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLITZ_LEECH, "Blitz Leech", "{5}{B}", &["Leech"], 5, 2)
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(opponents_creature())],
        Effect::seq(vec![Effect::pump(0, -2, -2), Effect::RemoveAllCounters(Objects::Target(0))]),
    )
    .with_text("When this creature enters, target creature an opponent controls gets -2/-2 until end of turn. Remove all counters from that creature."))
}
