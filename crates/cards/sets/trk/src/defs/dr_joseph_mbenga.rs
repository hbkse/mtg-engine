use crate::helpers::*;
use crate::ids::DR_JOSEPH_MBENGA;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Dr. Joseph M'Benga: Other creatures you control with counters on them have hexproof.
// If you would put one or more counters on a creature you control, put twice that many of each of those kinds of counters on that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DR_JOSEPH_MBENGA,
        "Dr. Joseph M'Benga",
        "{2}{G}{G}",
        &["Human", "Doctor"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::grant(
        creatures_you_control().other().with_any_counter(),
        Keyword::Hexproof,
    ))
    // Rules 614.1a / 122.6: "you would put", any kind, on a creature you control.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::CountersPut {
            on: creatures_you_control(),
            counter: None,
            by: Who::You,
            on_players: None,
        },
        instead: Instead::Double,
    }))
}
