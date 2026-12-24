use crate::ids::INUNDATE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Inundate: Return all nonblue creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INUNDATE, "Inundate", "{3}{U}{U}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::creature().not_color(Color::Blue),
        )),
    )
}
