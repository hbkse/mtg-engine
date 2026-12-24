use crate::helpers::*;
use crate::ids::KAVU_CHAMELEON;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Kavu Chameleon: This spell can't be countered.
// {G}: This creature becomes the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    let recolor = Effect::seq(vec![
        Effect::ChooseColor,
        // Rules 608.2d / 611.2c: the color chosen is fixed into the effect.
        Effect::Continuous {
            what: Objects::This,
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_chosen_color: true,
                ..Default::default()
            }),
            until_end_of_turn: true,
        },
    ]);
    CardDefinition::creature(
        KAVU_CHAMELEON,
        "Kavu Chameleon",
        "{3}{G}{G}",
        &["Kavu"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(
        Ability::activated(vec![mana("{G}")], vec![], recolor)
            .with_text("{G}: This creature becomes the color of your choice until end of turn."),
    )
}
