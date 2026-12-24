use crate::helpers::*;
use crate::ids::SIMIC_GUILDMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Simic Guildmage: ({G/U} can be paid with either {G} or {U}.)
// {1}{G}: Move a +1/+1 counter from target creature onto another target creature with the same controller.
// {1}{U}: Attach target Aura attached to a permanent to another permanent with the same controller.
pub fn card() -> CardDefinition {
    let same_controller = || {
        ObjectFilter::creature()
            .controlled_by_target_or_its_controller(0)
            .other_than_target(0)
    };
    // The permanent the target Aura is attached to.
    let its_host = || {
        ObjectFilter::permanent()
            .has_attached(ObjectFilter::permanent().with(Predicate::IsTarget(0)))
    };
    CardDefinition::creature(
        SIMIC_GUILDMAGE,
        "Simic Guildmage",
        "{G/U}{G/U}",
        &["Elf", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![
                TargetSpec::creature(),
                TargetSpec::object(same_controller()).separate_word(),
            ],
            // With different controllers as it resolves, nothing moves.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(1),
                    filter: same_controller(),
                },
                Effect::MoveCounters {
                    from: Objects::Target(0),
                    to: Objects::Target(1),
                    counter: Some(CounterKind::PlusOnePlusOne),
                    count: Some(Amount::Fixed(1)),
                },
            ),
        )
        .with_text("{1}{G}: Move a +1/+1 counter from target creature onto another target creature with the same controller."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .attached_to_permanent(),
            )],
            Effect::seq(vec![
                // Rules 701.3a-b: chosen as it resolves, not targeted: another
                // permanent the Aura could enchant, with the host's controller.
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent()
                        .attachable_by(0)
                        .whose_controller_controls(its_host())
                        .except(its_host()),
                    1,
                ).named("chosen"),
                Effect::Attach {
                    what: Objects::Target(0),
                    to: Objects::named("chosen"),
                },
            ]),
        )
        .with_text("{1}{U}: Attach target Aura attached to a permanent to another permanent with the same controller."),
    )
}
