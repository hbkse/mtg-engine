use crate::ids::FIGHT_TO_THE_DEATH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fight to the Death: Destroy all blocking creatures and all blocked creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIGHT_TO_THE_DEATH, "Fight to the Death", "{R}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature().any_of(vec![
            ObjectFilter::creature().with(Predicate::Blocked),
            ObjectFilter::creature().is_blocking(),
        ]))),
    )
}
