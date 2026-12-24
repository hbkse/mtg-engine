use crate::helpers::*;
use crate::ids::TOUCH_THE_SPIRIT_REALM;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Touch the Spirit Realm: When this enchantment enters, exile up to one target artifact or creature until this enchantment leaves the battlefield.
// Channel — {1}{W}, Discard this card: Exile target artifact or creature. Return it to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let artifact_or_creature = || {
        TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::creature(),
            ObjectFilter::permanent().with_type(mtg_engine_core::card::CardType::Artifact),
        ]))
    };
    CardDefinition::enchantment(TOUCH_THE_SPIRIT_REALM, "Touch the Spirit Realm", "{2}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![artifact_or_creature().optional()],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this enchantment enters, exile up to one target artifact or creature until this enchantment leaves the battlefield."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}"), Cost::DiscardThis],
                vec![artifact_or_creature()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // Rule 603.7c: the exiled card follows the target in the
                    // delayed ability's objects.
                    Effect::delayed(
                        DelayedAt::NextEndStep,
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                    ),
                ]),
            )
            .with_text("Channel — {1}{W}, Discard this card: Exile target artifact or creature. Return it to the battlefield under its owner's control at the beginning of the next end step."),
        )
}
