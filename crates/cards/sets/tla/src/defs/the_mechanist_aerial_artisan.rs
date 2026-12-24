use crate::helpers::*;
use crate::ids::THE_MECHANIST_AERIAL_ARTISAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Mechanist, Aerial Artisan: Whenever you cast a noncreature spell, create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// {T}: Until end of turn, target artifact token you control becomes a 3/1 Construct artifact creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_MECHANIST_AERIAL_ARTISAN,
        "The Mechanist, Aerial Artisan",
        "{2}{U}",
        &["Human", "Artificer", "Ally"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().not_type(Creature)),
            vec![],
            create_clue(),
        )
        .with_text("Whenever you cast a noncreature spell, create a Clue token."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Artifact).token(true),
            )
            .you_control()],
            // Rule 205.1b: a "[creature type] artifact creature" keeps its
            // other types and subtypes (a Clue stays a Clue) but its
            // creature types are replaced.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![Creature],
                    set_subtypes: Some(vec!["Construct".into()]),
                    set_base_pt: Some((3, 1)),
                    add_abilities: vec![Ability::Keyword(Flying)],
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text("{T}: Until end of turn, target artifact token you control becomes a 3/1 Construct artifact creature with flying."),
    )
}
