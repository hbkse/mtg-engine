use crate::helpers::*;
use crate::ids::METATHRAN_TRANSPORT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Metathran Transport: Flying
// This creature can't be blocked by blue creatures.
// {U}: Target creature becomes blue until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        METATHRAN_TRANSPORT,
        "Metathran Transport",
        "{1}{U}{U}",
        &["Metathran"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::Blue)),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![TargetSpec::creature()],
            // Rule 613.1e: a color-changing effect replaces its old colors.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Blue]),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text("{U}: Target creature becomes blue until end of turn."),
    )
}
