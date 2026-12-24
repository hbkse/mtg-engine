use crate::helpers::*;
use crate::ids::KOR_CHANT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Kor Chant: All damage that would be dealt this turn to target creature you control by a source of your choice is dealt to another target creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KOR_CHANT, "Kor Chant", "{2}{W}")
        // A source of damage may be a spell too: any zone.
        .spell(
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
            ],
            DamageShield::to(DamageTo::Target(0))
                .redirect_to(DamageTo::Target(1))
                .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
        )
}
