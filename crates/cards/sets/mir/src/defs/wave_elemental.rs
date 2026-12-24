use crate::helpers::*;
use crate::ids::WAVE_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wave Elemental: {U}, {T}, Sacrifice this creature: Tap up to three target creatures without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAVE_ELEMENTAL,
        "Wave Elemental",
        "{2}{U}{U}",
        &["Elemental"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap, Cost::SacrificeThis],
            vec![
                TargetSpec::object(ObjectFilter::creature().without_keyword(Keyword::Flying))
                    .up_to(Amount::Fixed(3)),
            ],
            Effect::Tap(Objects::EachTarget),
        )
        .with_text(
            "{U}, {T}, Sacrifice this creature: Tap up to three target creatures without flying.",
        ),
    )
}
