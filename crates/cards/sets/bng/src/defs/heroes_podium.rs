use crate::helpers::*;
use crate::ids::HEROES_PODIUM;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Heroes' Podium: Each legendary creature you control gets +1/+1 for each other legendary creature you control.
// {X}, {T}: Look at the top X cards of your library. You may reveal a legendary creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let legendary = || creatures_you_control().supertype(Supertype::Legendary);
    // Each affected creature has every other legendary creature as "other".
    let others = || Amount::Minus(Box::new(count(legendary())), Box::new(Amount::Fixed(1)));
    CardDefinition::artifact(HEROES_PODIUM, "Heroes' Podium", "{5}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: legendary(),
            power: others(),
            toughness: others(),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{X}"), Cost::Tap],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::X),
                    filter: ObjectFilter::card_in_library()
                        .with_type(mtg_engine_core::card::CardType::Creature)
                        .supertype(Supertype::Legendary),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("{X}, {T}: Look at the top X cards of your library. You may reveal a legendary creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
}
