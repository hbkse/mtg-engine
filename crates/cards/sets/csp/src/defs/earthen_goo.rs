use crate::ids::EARTHEN_GOO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Earthen Goo: Trample
// Cumulative upkeep {R} or {G} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// This creature gets +1/+1 for each age counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EARTHEN_GOO, "Earthen Goo", "{2}{R}", &["Ooze"], 2, 2)
        .with_keywords(&[Keyword::Trample])
        // Rule 702.24a: each age counter's {R} or {G} chosen separately.
        .with_ability(Ability::cumulative_upkeep("{R/G}"))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::age_counters(),
            toughness: Amount::age_counters(),
        }))
}
