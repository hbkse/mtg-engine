use crate::helpers::*;
use crate::ids::DEPTHSHAKER_TITAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine_core::target::*;

// Depthshaker Titan: When this creature enters, any number of target noncreature artifacts you control become 3/3 artifact creatures. Sacrifice them at the beginning of the next end step.
// Each artifact creature you control has melee, trample, and haste. (Whenever a creature with melee attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
pub fn card() -> CardDefinition {
    let artifact_creatures =
        || creatures_you_control().with(Predicate::Type(vec![CardType::Artifact]));
    let grant = |ability| {
        Ability::Static(StaticAbility::GrantAbility {
            filter: artifact_creatures(),
            ability: Box::new(ability),
        })
    };
    CardDefinition::creature(
        DEPTHSHAKER_TITAN,
        "Depthshaker Titan",
        "{5}{R}{R}",
        &["Robot"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .not_type(CardType::Creature)
                        .you_control(),
                )
                .any_number(),
            ],
            Effect::seq(vec![
                Effect::call("them", Objects::EachTarget),
                // Rules 611.2a / 205.1b: no duration, and they keep their
                // other types.
                Effect::Continuous {
                    what: Objects::named("them"),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_base_pt: Some((3, 3)),
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::sacrifice(Objects::named("them")),
                ),
            ]),
        )
        .with_text("When this creature enters, any number of target noncreature artifacts you control become 3/3 artifact creatures. Sacrifice them at the beginning of the next end step."),
    )
    .with_ability(grant(Ability::melee()))
    .with_ability(grant(Ability::Keyword(Keyword::Trample)))
    .with_ability(grant(Ability::Keyword(Keyword::Haste)))
}
