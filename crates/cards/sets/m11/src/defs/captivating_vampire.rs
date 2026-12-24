use crate::ids::CAPTIVATING_VAMPIRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Captivating Vampire: Other Vampire creatures you control get +1/+1.
// Tap five untapped Vampires you control: Gain control of target creature. It becomes a Vampire in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTIVATING_VAMPIRE,
        "Captivating Vampire",
        "{1}{B}{B}",
        &["Vampire"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .subtype("Vampire")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            // Rule 302.6: no {T} symbol, so summoning-sick Vampires (this
            // one included) can pay it.
            vec![Cost::tap_matching(ObjectFilter::permanent()
                    .subtype("Vampire")
                    .you_control(), 5)],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                // No duration: both last indefinitely (rule 611.2a).
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_subtypes: vec!["Vampire".into()],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("Tap five untapped Vampires you control: Gain control of target creature. It becomes a Vampire in addition to its other types."),
    )
}
