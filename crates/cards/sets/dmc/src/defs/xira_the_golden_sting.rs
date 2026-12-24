use crate::helpers::*;
use crate::ids::XIRA_THE_GOLDEN_STING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Xira, the Golden Sting: Flying, haste
// Whenever Xira attacks, put an egg counter on another target creature without an egg counter on it. When that creature dies, if it has an egg counter on it, draw a card and create a 1/1 black Insect creature token with flying.
pub fn card() -> CardDefinition {
    let egg = || named("egg");
    CardDefinition::creature(
        XIRA_THE_GOLDEN_STING,
        "Xira, the Golden Sting",
        "{1}{B}{R}{G}",
        &["Insect", "Assassin"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .other()
                    .with(Predicate::Not(Box::new(Predicate::Counter(egg())))),
            )],
            Effect::seq(vec![
                put_counters(Objects::Target(0), egg(), 1),
                // Rule 603.7: "it" is the creature as it last existed.
                Effect::delayed(
                    DelayedAt::LeavesBattlefield {
                        target: Objects::Target(0),
                        to_graveyard: true,
                        to_exile: false,
                        elsewhere: false,
                    },
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Triggering,
                            filter: ObjectFilter::in_zone(FilterZone::Any).with_counter(egg()),
                        },
                        Effect::seq(vec![
                            Effect::draw(1),
                            Effect::create_tokens(
                                token("dmu", token_ids::INSECT_1_1_BLACK_FLYING),
                                1,
                            ),
                        ]),
                    ),
                ),
            ]),
        )
        .with_text("Whenever Xira attacks, put an egg counter on another target creature without an egg counter on it. When that creature dies, if it has an egg counter on it, draw a card and create a 1/1 black Insect creature token with flying."),
    )
}
