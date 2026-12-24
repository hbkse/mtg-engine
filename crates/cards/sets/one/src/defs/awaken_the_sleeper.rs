use crate::ids::AWAKEN_THE_SLEEPER;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Awaken the Sleeper: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. If it's equipped, you may destroy all Equipment attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AWAKEN_THE_SLEEPER, "Awaken the Sleeper", "{3}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Haste),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().equipped(true),
                },
                Effect::Optional {
                    effect: Box::new(Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent()
                            .subtype("Equipment")
                            .attached_to(ObjectFilter::creature().with(Predicate::IsTarget(0))),
                    ))),
                },
            ),
        ]),
    )
}
