use crate::ids::MARINA_VENDRELL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Marina Vendrell: When Marina Vendrell enters, reveal the top seven cards of your library. Put all enchantment cards from among them into your hand and the rest on the bottom of your library in a random order.
// {T}: Lock or unlock a door of target Room you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARINA_VENDRELL,
        "Marina Vendrell",
        "{W}{U}{B}{R}{G}",
        &["Human", "Warlock"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // Rule 701.20a: the cards are revealed.
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(7)),
            }),
            // "All enchantment cards": every match is taken (the minimum
            // is capped at the candidates).
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(7),
                filter: ObjectFilter::card_in_library().with_type(CardType::Enchantment),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        ]))
        .with_text("When Marina Vendrell enters, reveal the top seven cards of your library. Put all enchantment cards from among them into your hand and the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Room").you_control(),
            )],
            // Rules 709.5f-g.
            Effect::lock_or_unlock_door(Objects::Target(0)),
        )
        .with_text("{T}: Lock or unlock a door of target Room you control. Activate only as a sorcery."),
    )
}
