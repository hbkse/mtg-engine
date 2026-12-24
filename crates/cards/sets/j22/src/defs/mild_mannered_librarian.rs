use crate::helpers::*;
use crate::ids::MILD_MANNERED_LIBRARIAN;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Mild-Mannered Librarian: {3}{G}: This creature becomes a Werewolf. Put two +1/+1 counters on it and you draw a card. Activate only once.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MILD_MANNERED_LIBRARIAN,
        "Mild-Mannered Librarian",
        "{G}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        once_ever: true,
        ..ActivatedAbility::new(vec![mana("{3}{G}")], vec![], Effect::seq(vec![
            Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(strings(&["Werewolf"])),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
            Effect::plus_one_counters_on_self(2),
            Effect::draw(1),
        ]))
    }).with_text("{3}{G}: This creature becomes a Werewolf. Put two +1/+1 counters on it and you draw a card. Activate only once."))
}
