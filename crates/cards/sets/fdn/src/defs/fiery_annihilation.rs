use crate::ids::FIERY_ANNIHILATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fiery Annihilation: Fiery Annihilation deals 5 damage to target creature. Exile up to one target Equipment attached to that creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIERY_ANNIHILATION, "Fiery Annihilation", "{2}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::permanent().subtype("Equipment"))
                .optional()
                .attached_to_target(0),
        ],
        Effect::seq(vec![
            Effect::exile_instead_of_dying(Objects::Target(0)),
            Effect::damage(5, 0),
            Effect::exile(Objects::Target(1)),
        ]),
    )
}
