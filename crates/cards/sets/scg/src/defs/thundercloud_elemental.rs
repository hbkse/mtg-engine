use crate::helpers::*;
use crate::ids::THUNDERCLOUD_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Thundercloud Elemental: Flying
// {3}{U}: Tap all creatures with toughness 2 or less.
// {3}{U}: All other creatures lose flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERCLOUD_ELEMENTAL,
        "Thundercloud Elemental",
        "{5}{U}{U}",
        &["Elemental"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![],
            Effect::Tap(Objects::Matching(ObjectFilter::creature().max_toughness(2))),
        )
        .with_text("{3}{U}: Tap all creatures with toughness 2 or less."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![],
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::creature().other()),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Flying],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{3}{U}: All other creatures lose flying until end of turn."),
    )
}
