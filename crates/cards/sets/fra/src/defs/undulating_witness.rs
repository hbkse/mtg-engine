use crate::helpers::*;
use crate::ids::UNDULATING_WITNESS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Undulating Witness: Flying {2}: This creature gets +1/-1 until end of turn. Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDULATING_WITNESS,
        "Undulating Witness",
        "{4}{U}",
        &["Serpent"],
        3,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(vec![mana("{2}")], vec![], Effect::pump_self(1, -1))
            .with_text("{2}: This creature gets +1/-1 until end of turn."),
    )
    .with_ability(Ability::typecycling("Basic land", "{2}"))
}
