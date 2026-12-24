use crate::ids::KOR_DIRGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Kor Dirge: All damage that would be dealt this turn to target creature you control by a source of your choice is dealt to another target creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KOR_DIRGE, "Kor Dirge", "{2}{B}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().you_control()),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        // A source of damage may be a spell too: any zone.
        DamageShield::to(DamageTo::Target(0))
            .redirect_to(DamageTo::Target(1))
            .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
    )
}
