use crate::ids::FUMBLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Fumble: Return target creature to its owner's hand. Gain control of all Auras and Equipment that were attached to it, then attach them to another creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FUMBLE, "Fumble", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 608.2h: what was attached to it as it was returned.
            Effect::call(
                "worn",
                Objects::Matching(
                    ObjectFilter::permanent()
                        .any_of(vec![
                            ObjectFilter::permanent().subtype("Aura"),
                            ObjectFilter::permanent().subtype("Equipment"),
                        ])
                        .attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
                ),
            ),
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::GainControl {
                what: Objects::named("worn"),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::named("worn"),
                        what: Aggregate::Count,
                    },
                    n: 1,
                },
                Effect::seq(vec![
                    // One creature they can all be attached to, if there is
                    // one (it isn't a target); else they stay unattached.
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::creature()
                            .other_than_target(0)
                            .attachable_by_all(Objects::named("worn")),
                        1,
                    )
                    .named("wearer"),
                    Effect::Attach {
                        what: Objects::named("worn"),
                        to: Objects::named("wearer"),
                    },
                ]),
            ),
        ]),
    )
}
