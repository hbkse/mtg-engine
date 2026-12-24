use crate::ids::FELL_GRAVSHIP;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Lifelink},
};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Fell Gravship: When this Spacecraft enters, mill three cards, then return a creature or Spacecraft card from your graveyard to your hand.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 8+ | Flying, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FELL_GRAVSHIP, "Fell Gravship", "{2}{B}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(3, 2)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: ObjectFilter::card_in_graveyard().any_of(vec![
                        ObjectFilter::card_in_graveyard().with_type(Creature),
                        ObjectFilter::card_in_graveyard().subtype("Spacecraft"),
                    ]),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]))
            .with_text("When this Spacecraft enters, mill three cards, then return a creature or Spacecraft card from your graveyard to your hand."),
        )
        .with_ability(Ability::station())
        .station_symbol(
            8,
            vec![Ability::Keyword(Flying), Ability::Keyword(Lifelink)],
            true,
        )
}
