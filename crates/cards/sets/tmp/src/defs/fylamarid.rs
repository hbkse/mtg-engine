use crate::helpers::*;
use crate::ids::FYLAMARID;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fylamarid: Flying
// This creature can't be blocked by blue creatures.
// {U}: Target creature becomes blue until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FYLAMARID,
        "Fylamarid",
        "{1}{U}{U}",
        &["Squid", "Beast"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::Blue)),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![TargetSpec::creature()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Blue]),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{U}: Target creature becomes blue until end of turn."),
    )
}
