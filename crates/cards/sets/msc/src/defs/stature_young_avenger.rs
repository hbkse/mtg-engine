use crate::helpers::*;
use crate::ids::STATURE_YOUNG_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Stature, Young Avenger: Reach (This creature can block creatures with flying.)
// Whenever you cast a noncreature spell, Stature has base power and toughness 4/4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STATURE_YOUNG_AVENGER,
        "Stature, Young Avenger",
        "{1}{R/G}",
        &["Human", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_base_pt: Some((4, 4)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("Whenever you cast a noncreature spell, Stature has base power and toughness 4/4 until end of turn."),
    )
}
