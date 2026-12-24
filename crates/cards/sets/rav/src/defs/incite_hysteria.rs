use crate::helpers::*;
use crate::ids::INCITE_HYSTERIA;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Incite Hysteria: Radiance — Until end of turn, target creature and each other creature that shares a color with it gain "This creature can't block."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INCITE_HYSTERIA, "Incite Hysteria", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_ability(
            Objects::Matching(radiance(ObjectFilter::creature())),
            Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBlock,
            }),
        ),
    )
}
