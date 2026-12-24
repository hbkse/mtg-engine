use crate::helpers::*;
use crate::ids::TEGWYLL_DUKE_OF_SPLENDOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tegwyll, Duke of Splendor: Flying, deathtouch
// Other Faeries you control get +1/+1.
// Whenever another Faerie you control dies, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    let other_faeries = || {
        ObjectFilter::permanent()
            .subtype("Faerie")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        TEGWYLL_DUKE_OF_SPLENDOR,
        "Tegwyll, Duke of Splendor",
        "{1}{U}{B}",
        &["Faerie", "Noble"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
    .with_ability(Ability::anthem(other_faeries(), 1, 1))
    .with_ability(
        Ability::triggered(
            // Rule 700.4: a noncreature permanent dies too.
            Trigger::dies(other_faeries()),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text(
            "Whenever another Faerie you control dies, you draw a card and you lose 1 life.",
        ),
    )
}
