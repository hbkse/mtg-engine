use crate::helpers::*;
use crate::ids::VINTARA_ELEPHANT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Vintara Elephant: Trample
// {3}: This creature loses trample until end of turn. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VINTARA_ELEPHANT, "Vintara Elephant", "{4}{G}", &["Elephant"], 4, 3)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            // Rule 602.1b: any player may activate it.
            Ability::Activated(ActivatedAbility {
                activator: Activator::AnyPlayer,
                ..ActivatedAbility::new(
                    vec![mana("{3}")],
                    vec![],
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            lose_keywords: vec![Keyword::Trample],
                            ..Default::default()
                        }),
                    ),
                )
            })
            .with_text("{3}: This creature loses trample until end of turn. Any player may activate this ability."),
        )
}
