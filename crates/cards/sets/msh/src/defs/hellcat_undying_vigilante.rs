use crate::ids::HELLCAT_UNDYING_VIGILANTE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;

// Hellcat, Undying Vigilante: Haste
// When Hellcat dies, return her to the battlefield under her owner's control with a +1/+1 counter on her. She loses all abilities and gains haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELLCAT_UNDYING_VIGILANTE,
        "Hellcat, Undying Vigilante",
        "{G}{G}",
        &["Human", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
            }.named("entered"),
            // Rules 613.1f, 611.2a: an effect with no duration, losing her
            // abilities then gaining haste (the same layer, in that order).
            Effect::Continuous {
                what: Objects::named("entered"),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    add_abilities: vec![Ability::Keyword(Haste)],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        ]))
        .with_text("When Hellcat dies, return her to the battlefield under her owner's control with a +1/+1 counter on her. She loses all abilities and gains haste."),
    )
}
