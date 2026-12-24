use crate::helpers::*;
use crate::ids::UNCLES_MUSINGS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, Together};

// Uncle's Musings: Converge — Return up to X permanent cards from your graveyard to your hand, where X is the number of colors of mana spent to cast this spell.
// Exile Uncle's Musings.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNCLES_MUSINGS, "Uncle's Musings", "{2}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Not targeted: chosen as it resolves (rule 608.2d).
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: permanent_card(FilterZone::Graveyard),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![Together::AtMost(colors_spent())],
            },
            Effect::exile(Objects::This),
        ]),
    )
}
