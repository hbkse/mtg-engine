use crate::helpers::*;
use crate::ids::CYBERDRIVE_AWAKENER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Cyberdrive Awakener: Flying
// Other artifact creatures you control have flying.
// When this creature enters, each noncreature artifact you control becomes a 4/4 artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CYBERDRIVE_AWAKENER,
        "Cyberdrive Awakener", "{5}{U}", &["Construct"], 4, 4)
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::grant(
        creatures_you_control()
            .with(Predicate::Type(vec![CardType::Artifact]))
            .other(),
        Keyword::Flying,
    ))
    .with_ability(
        Ability::when_enters(
            // Rule 205.1b: they keep their other types and subtypes.
            Effect::until_end_of_turn(
                Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .not_type(CardType::Creature)
                        .you_control(),
                ),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((4, 4)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("When this creature enters, each noncreature artifact you control becomes a 4/4 artifact creature until end of turn."),
    )
}
