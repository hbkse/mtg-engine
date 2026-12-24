use crate::helpers::*;
use crate::ids::TAKENUMA_ABANDONED_MIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Takenuma, Abandoned Mire: {T}: Add {B}.
// Channel — {3}{B}, Discard this card: Mill three cards, then return a creature or planeswalker card from your graveyard to your hand. This ability costs {1} less to activate for each legendary creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(TAKENUMA_ABANDONED_MIRE, "Takenuma, Abandoned Mire")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(legendary_channel(
            "{3}{B}",
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::GraveyardOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_graveyard()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
            "Channel — {3}{B}, Discard this card: Mill three cards, then return a creature or planeswalker card from your graveyard to your hand. This ability costs {1} less to activate for each legendary creature you control.",
        ))
}
