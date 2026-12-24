use crate::ids::LILIANAS_STANDARD_BEARER;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Liliana's Standard Bearer: Flash
// When this creature enters, draw X cards, where X is the number of creatures that died under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LILIANAS_STANDARD_BEARER,
        "Liliana's Standard Bearer",
        "{2}{B}",
        &["Zombie", "Knight"],
        3,
        1,
    )
    .with_keywords(&[Flash])
    .with_ability(
        // Rule 700.4: each creature is judged as it last existed.
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::count_this_turn(EventFilter::dies(
                ObjectFilter::creature().you_control(),
            )),
        })
        .with_text("When this creature enters, draw X cards, where X is the number of creatures that died under your control this turn."),
    )
}
