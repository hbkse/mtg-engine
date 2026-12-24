use crate::helpers::*;
use crate::ids::KENKU_ARTIFICER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kenku Artificer: Homunculus Servant — When this creature enters, put three +1/+1 counters on up to one target noncreature artifact. That artifact becomes a 0/0 Homunculus artifact creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KENKU_ARTIFICER, "Kenku Artificer", "{2}{U}", &["Bird", "Artificer"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .not_type(CardType::Creature),
                )
                .optional(),
            ],
            Effect::seq(vec![
                plus_one(Objects::Target(0), 3),
                // No duration (611.2a). Rule 205.1b: it keeps its other
                // types, but not other creature types.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Artifact, CardType::Creature],
                        lose_all_creature_types: true,
                        add_subtypes: strings(&["Homunculus"]),
                        set_base_pt: Some((0, 0)),
                        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("Homunculus Servant — When this creature enters, put three +1/+1 counters on up to one target noncreature artifact. That artifact becomes a 0/0 Homunculus artifact creature with flying."),
    )
}
