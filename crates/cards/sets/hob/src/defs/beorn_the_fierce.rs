use crate::helpers::*;
use crate::ids::BEORN_THE_FIERCE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Beorn the Fierce: Trample
// Other Bears you control get +2/+2.
// At the beginning of combat on your turn, put a trample counter on up to one target creature you control. It becomes a Bear in addition to its other types. Then if you control three or more Bears, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEORN_THE_FIERCE,
        "Beorn the Fierce",
        "{3}{G}{G}",
        &["Bear", "Shapeshifter", "Warrior"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().you_control().subtype("Bear").other(),
        2,
        2,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control()).optional()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), named("trample"), 1),
                // No duration: it stays a Bear for as long as it's this
                // object (rule 611.2a).
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_subtypes: strings(&["Bear"]),
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
                Effect::when(
                    control_at_least(ObjectFilter::permanent().subtype("Bear"), 3),
                    Effect::draw(2),
                ),
            ]),
        )
        .with_text("At the beginning of combat on your turn, put a trample counter on up to one target creature you control. It becomes a Bear in addition to its other types. Then if you control three or more Bears, draw two cards."),
    )
}
