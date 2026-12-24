use crate::helpers::*;
use crate::ids::BOGARDAN_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bogardan Phoenix: Flying
// When this creature dies, exile it if it had a death counter on it. Otherwise, return it to the battlefield under your control and put a death counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGARDAN_PHOENIX,
        "Bogardan Phoenix",
        "{2}{R}{R}{R}",
        &["Phoenix"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_dies(Effect::if_else(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().with_counter(named("death")),
            },
            Effect::exile(Objects::This),
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                }
                .named("entered"),
                put_counters(Objects::named("entered"), named("death"), 1),
            ]),
        ))
        .with_text("When this creature dies, exile it if it had a death counter on it. Otherwise, return it to the battlefield under your control and put a death counter on it."),
    )
}
