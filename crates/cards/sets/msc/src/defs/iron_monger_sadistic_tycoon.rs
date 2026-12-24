use crate::helpers::*;
use crate::ids::IRON_MONGER_SADISTIC_TYCOON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Iron Monger, Sadistic Tycoon: Flying
// Whenever a creature you control connives, put a +1/+1 counter on each Villain you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_MONGER_SADISTIC_TYCOON,
        "Iron Monger, Sadistic Tycoon",
        "{2}{B}",
        &["Human", "Villain"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Connived).object(creatures_you_control())),
            vec![],
            plus_one_counter(Objects::Matching(
                ObjectFilter::permanent().subtype("Villain").you_control(),
            )),
        )
        .with_text("Whenever a creature you control connives, put a +1/+1 counter on each Villain you control."),
    )
}
