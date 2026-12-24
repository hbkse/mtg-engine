use crate::helpers::*;
use crate::ids::RIBBON_SNAKE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Ribbon Snake: Flying
// {2}: This creature loses flying until end of turn. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIBBON_SNAKE, "Ribbon Snake", "{1}{U}{U}", &["Snake"], 2, 3)
        .with_keywords(&[Flying])
        .with_ability(
            // Rule 602.1b: any player may activate it.
            Ability::Activated(ActivatedAbility {
                activator: Activator::AnyPlayer,
                ..ActivatedAbility::new(vec![mana("{2}")], vec![], Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Flying],
                        ..Default::default()
                    }),
                ))
            })
            .with_text("{2}: This creature loses flying until end of turn. Any player may activate this ability."),
        )
}
