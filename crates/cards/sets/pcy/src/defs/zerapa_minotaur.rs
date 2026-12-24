use crate::helpers::*;
use crate::ids::ZERAPA_MINOTAUR;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Zerapa Minotaur: First strike
// {2}: This creature loses first strike until end of turn. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZERAPA_MINOTAUR, "Zerapa Minotaur", "{2}{R}{R}", &["Minotaur"], 3, 3)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            // Rule 602.1b: any player may activate it.
            Ability::Activated(ActivatedAbility {
                activator: Activator::AnyPlayer,
                ..ActivatedAbility::new(
                    vec![mana("{2}")],
                    vec![],
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            lose_keywords: vec![Keyword::FirstStrike],
                            ..Default::default()
                        }),
                    ),
                )
            })
            .with_text("{2}: This creature loses first strike until end of turn. Any player may activate this ability."),
        )
}
