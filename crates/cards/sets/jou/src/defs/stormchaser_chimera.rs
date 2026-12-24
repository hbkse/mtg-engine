use crate::helpers::*;
use crate::ids::STORMCHASER_CHIMERA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Stormchaser Chimera: Flying
// {2}{U}{R}: Scry 1, then reveal the top card of your library. This creature gets +X/+0 until end of turn, where X is that card's mana value. (To scry 1, look at the top card of your library, then you may put that card on the bottom.)
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        STORMCHASER_CHIMERA,
        "Stormchaser Chimera",
        "{2}{U}{R}",
        &["Chimera"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::scry(1),
                Effect::Reveal(top()),
                Effect::SetX(Amount::Aggregate {
                    over: top(),
                    what: Aggregate::GreatestManaValue,
                }),
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::X,
                    toughness: Amount::Fixed(0),
                },
            ]),
        )
        .with_text("{2}{U}{R}: Scry 1, then reveal the top card of your library. This creature gets +X/+0 until end of turn, where X is that card's mana value. (To scry 1, look at the top card of your library, then you may put that card on the bottom.)"),
    )
}
