use crate::helpers::*;
use crate::ids::GRAN_PULSE_OCHU;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::FilterZone;

// Gran Pulse Ochu: Deathtouch
// {8}: Until end of turn, this creature gets +1/+1 for each permanent card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAN_PULSE_OCHU,
        "Gran Pulse Ochu",
        "{G}",
        &["Plant", "Beast"],
        1,
        1,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::activated(
            vec![mana("{8}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: count(permanent_card(FilterZone::Graveyard).you_own()),
                toughness: count(permanent_card(FilterZone::Graveyard).you_own()),
            },
        )
        .with_text("{8}: Until end of turn, this creature gets +1/+1 for each permanent card in your graveyard."),
    )
}
