use crate::helpers::*;
use crate::ids::CHIMERIC_EGG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Chimeric Egg: Whenever an opponent casts a nonartifact spell, put a charge counter on this artifact.
// Remove three charge counters from this artifact: This artifact becomes a 6/6 Construct artifact creature with trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHIMERIC_EGG, "Chimeric Egg", "{3}")
.with_ability(Ability::triggered(Trigger::casts(Who::Opponent, ObjectFilter::spell().not_type(CardType::Artifact)), vec![], put_counters(Objects::This, named("charge"), 1)).with_text("Whenever an opponent casts a nonartifact spell, put a charge counter on this artifact."))
.with_ability(Ability::activated(vec![Cost::RemoveCounters { counter: named("charge"), count: 3 }], vec![], animates("Construct", 6, 6, &[Keyword::Trample])).with_text("Remove three charge counters from this artifact: This artifact becomes a 6/6 Construct artifact creature with trample until end of turn."))
}
