use crate::helpers::*;
use crate::ids::VENOM_EDDIE_BROCK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Venom, Eddie Brock: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever another creature dies, put a +1/+1 counter on Venom. If that creature was a Villain, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENOM_EDDIE_BROCK,
        "Venom, Eddie Brock",
        "{4}{B}{B}",
        &["Symbiote", "Villain"],
        6,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                // "Was": as it last existed on the battlefield (rule 603.10a).
                Effect::when(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Villain"),
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Whenever another creature dies, put a +1/+1 counter on Venom. If that creature was a Villain, draw a card."),
    )
}
