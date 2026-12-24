use crate::ids::ANIMATING_FAERIE_BRING_TO_LIFE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Animating Faerie: Flying
// // Bring to Life: Target noncreature artifact you control becomes a 0/0 artifact creature. Put four +1/+1 counters on it. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANIMATING_FAERIE_BRING_TO_LIFE,
        "Animating Faerie",
        "{2}{U}",
        &["Faerie"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_adventure(
        CardDefinition::sorcery(ANIMATING_FAERIE_BRING_TO_LIFE, "Bring to Life", "{2}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .not_type(CardType::Creature)
                        .you_control(),
                )],
                Effect::seq(vec![
                    // No duration (611.2a): it stays a creature.
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            set_base_pt: Some((0, 0)),
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(4),
                    },
                ]),
            ),
    )
}
