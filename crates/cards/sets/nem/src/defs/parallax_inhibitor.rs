use crate::helpers::*;
use crate::ids::PARALLAX_INHIBITOR;
use mtg_engine_core::ability::{Ability, Cost, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Parallax Inhibitor: {1}, {T}, Sacrifice this artifact: Put a fade counter on each permanent with fading you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PARALLAX_INHIBITOR, "Parallax Inhibitor", "{2}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(
                        ObjectFilter::permanent()
                            .you_control()
                            .with_keyword_ability(KeywordAbility::Fading, true),
                    ),
                    counter: CounterKind::fade(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{1}, {T}, Sacrifice this artifact: Put a fade counter on each permanent with fading you control."),
        )
}
