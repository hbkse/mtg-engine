use crate::helpers::*;
use crate::ids::ANGELIC_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};

// Angelic Guardian: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever one or more creatures you control attack, they gain indestructible until end of turn. (Damage and effects that say "destroy" don't destroy them.)
pub fn card() -> CardDefinition {
    // Rules 508.3d / 603.2c: one trigger for the declaration; "they" are the
    // creatures declared as attackers then (`Objects::named("them")`), not
    // whatever is attacking as it resolves.
    CardDefinition::creature(
        ANGELIC_GUARDIAN,
        "Angelic Guardian",
        "{4}{W}{W}",
        &["Angel"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked).object(creatures_you_control()),
            ),
            vec![],
            Effect::gain_keyword(Objects::named("them"), Keyword::Indestructible),
        )
        .with_text("Whenever one or more creatures you control attack, they gain indestructible until end of turn."),
    )
}
