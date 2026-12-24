use crate::helpers::*;
use crate::ids::SAHEELI_THE_SUNS_BRILLIANCE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine_core::target::TargetSpec;

// Saheeli, the Sun's Brilliance: {U}{R}, {T}: Create a token that's a copy of another target creature or artifact you control, except it's an artifact in addition to its other types. It gains haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAHEELI_THE_SUNS_BRILLIANCE,
        "Saheeli, the Sun's Brilliance",
        "{U}{R}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{U}{R}"), Cost::Tap],
            vec![TargetSpec::object(artifact_or_creature().you_control().other())],
            Effect::seq(vec![
                // Rule 707.9b: the exception is part of the copiable values.
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::Target(0),
                    count: 1.into(),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions {
                        add_types: vec![CardType::Artifact],
                        ..Default::default()
                    },
}.named("created"),
                // "It gains haste": an effect of this ability, not a copy
                // exception.
                Effect::Continuous {
                    what: Objects::named("created"),
                    kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                        Keyword::Haste,
                    ))),
                    until_end_of_turn: false,
                },
                // Rule 603.7c: the token follows the target in the delayed
                // ability's objects.
                Effect::delayed(DelayedAt::NextEndStep, Effect::sacrifice(Objects::named("created"))),
            ]),
        )
        .with_text("{U}{R}, {T}: Create a token that's a copy of another target creature or artifact you control, except it's an artifact in addition to its other types. It gains haste. Sacrifice it at the beginning of the next end step."),
    )
}
