use crate::helpers::*;
use crate::ids::INDIGO_FAERIE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Indigo Faerie: Flying
// {U}: Target permanent becomes blue in addition to its other colors until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDIGO_FAERIE,
        "Indigo Faerie",
        "{1}{U}",
        &["Faerie", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_colors: vec![Color::Blue],
                    ..Default::default()
                }),
            ),
        )
        .with_text(
            "{U}: Target permanent becomes blue in addition to its other colors until end of turn.",
        ),
    )
}
