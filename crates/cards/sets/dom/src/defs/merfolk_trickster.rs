use crate::ids::MERFOLK_TRICKSTER;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Merfolk Trickster: Flash
// When this creature enters, tap target creature an opponent controls. It loses all abilities until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_TRICKSTER,
        "Merfolk Trickster",
        "{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_all_abilities: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            ]),
        )
        .with_text("When this creature enters, tap target creature an opponent controls. It loses all abilities until end of turn."),
    )
}
