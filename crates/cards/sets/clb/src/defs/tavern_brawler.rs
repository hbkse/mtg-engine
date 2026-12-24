use crate::helpers::*;
use crate::ids::TAVERN_BRAWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Tavern Brawler: Commander creatures you own have "At the beginning of your upkeep, exile the top card of your library. This creature gets +X/+0 until end of turn, where X is that card's mana value. You may play that card this turn."
pub fn card() -> CardDefinition {
    background(TAVERN_BRAWLER, "Tavern Brawler", "{2}{R}").with_ability(commander_creatures_have(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Quantity {
                        of: Objects::named("exiled"),
                        what: Quantity::ManaValue,
                    },
                    toughness: Amount::Fixed(0),
                },
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, exile the top card of your library. This creature gets +X/+0 until end of turn, where X is that card's mana value. You may play that card this turn."),
    ))
}
