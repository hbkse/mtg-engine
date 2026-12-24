use crate::ids::CONDUCT_ELECTRICITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::{Amount, DamageTo, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Conduct Electricity: Conduct Electricity deals 6 damage to target creature and 2 damage to up to one target creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONDUCT_ELECTRICITY, "Conduct Electricity", "{4}{R}").spell(
        vec![
            TargetSpec::creature(),
            // A second word "target": the token may also be the first
            // target (115.3).
            TargetSpec::object(ObjectFilter::creature().token(true))
                .optional()
                .separate_word(),
        ],
        Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(6)),
                (DamageTo::Target(1), Amount::Fixed(2)),
            ],
        ),
    )
}
