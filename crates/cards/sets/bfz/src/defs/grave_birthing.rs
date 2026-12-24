use crate::helpers::*;
use crate::ids::GRAVE_BIRTHING;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grave Birthing: Devoid (This card has no color.)
// Target opponent exiles a card from their graveyard. You create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRAVE_BIRTHING, "Grave Birthing", "{2}{B}")
        .devoid()
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Target(0),
                    from: CardSource::GraveyardOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_graveyard(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 1),
                Effect::draw(1),
            ]),
        )
}
