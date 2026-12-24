use crate::helpers::*;
use crate::ids::MUXUS_GOBLIN_GRANDEE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Muxus, Goblin Grandee: When Muxus enters, reveal the top six cards of your library. Put all Goblin creature cards with mana value 5 or less from among them onto the battlefield and the rest on the bottom of your library in a random order.
// Whenever Muxus attacks, it gets +1/+1 until end of turn for each other Goblin you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MUXUS_GOBLIN_GRANDEE, "Muxus, Goblin Grandee", "{4}{R}{R}", &["Goblin", "Noble"], 4, 4)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::reveal_top(Amount::Fixed(6)),
                // "All": every match is taken, no choice (608.2d).
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .subtype("Goblin")
                        .max_mana_value(5),
                    min: u32::MAX,
                    max: u32::MAX,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            ]))
            .with_text("When Muxus enters, reveal the top six cards of your library. Put all Goblin creature cards with mana value 5 or less from among them onto the battlefield and the rest on the bottom of your library in a random order."),
        )
        .with_ability(
            Ability::when_attacks(Effect::Pump {
                what: Objects::This,
                power: count(ObjectFilter::permanent().subtype("Goblin").you_control().other()),
                toughness: count(ObjectFilter::permanent().subtype("Goblin").you_control().other()),
            })
            .with_text("Whenever Muxus attacks, it gets +1/+1 until end of turn for each other Goblin you control."),
        )
}
