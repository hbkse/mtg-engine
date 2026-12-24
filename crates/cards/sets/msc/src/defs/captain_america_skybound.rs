use crate::helpers::*;
use crate::ids::CAPTAIN_AMERICA_SKYBOUND;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Captain America, Skybound: Flying, vigilance
// Battalion — Whenever Captain America and at least two other creatures attack, put a +1/+1 counter on each attacking creature. They gain indestructible until end of turn. (Damage and effects that say "destroy" don't destroy them.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_AMERICA_SKYBOUND,
        "Captain America, Skybound",
        "{3}{W}{W}",
        &["Human", "Soldier", "Hero"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            battalion(),
            vec![],
            Effect::seq(vec![
                Effect::call(
                    "attackers",
                    Objects::Matching(ObjectFilter::creature().attacking()),
                ),
                plus_one_counter_on(Objects::named("attackers")),
                Effect::gain_keyword(Objects::named("attackers"), Keyword::Indestructible),
            ]),
        )
        .with_text("Battalion — Whenever Captain America and at least two other creatures attack, put a +1/+1 counter on each attacking creature. They gain indestructible until end of turn."),
    )
}
