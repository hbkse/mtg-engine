use crate::ids::MOBILIZER_MECH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mobilizer Mech: Flying
// Whenever this Vehicle becomes crewed, up to one other target Vehicle you control becomes an artifact creature until end of turn.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOBILIZER_MECH, "Mobilizer Mech", "{1}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::becomes_crewed(ObjectFilter::attached_self()),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Vehicle").you_control().other(),
                )
                .optional()],
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Artifact, CardType::Creature],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("Whenever this Vehicle becomes crewed, up to one other target Vehicle you control becomes an artifact creature until end of turn."),
        )
        .with_ability(Ability::crew(3))
}
