use crate::helpers::*;
use crate::ids::SHURI_WAKANDAN_INVENTOR;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shuri, Wakandan Inventor: Artifact spells you cast cost {1} less to cast.
// {1}, {T}: Target artifact you control becomes a copy of a second target artifact you control until end of turn, except it isn't legendary. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let artifact_you_control = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    CardDefinition::creature(
        SHURI_WAKANDAN_INVENTOR,
        "Shuri, Wakandan Inventor",
        "{1}{U}",
        &["Human", "Artificer", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Artifact),
        amount: 1,
        per: None,
    }))
    .with_ability(
        activated(
            vec![mana("{1}"), Cost::Tap],
            vec![
                TargetSpec::object(artifact_you_control()),
                TargetSpec::object(artifact_you_control().other_than_target(0)),
            ],
            // Rules 707.4 / 611.2a: the first target copies the second
            // until end of turn.
            Effect::BecomeCopy {
                what: Objects::Target(0),
                of: Objects::Target(1),
                except: CopyExceptions {
                    not_legendary: true,
                    ..Default::default()
                },
                keep_this_ability: false,
                until_end_of_turn: true,
            },
            true,
            false,
            None,
        )
        .with_text("{1}, {T}: Target artifact you control becomes a copy of a second target artifact you control until end of turn, except it isn't legendary. Activate only as a sorcery."),
    )
}
