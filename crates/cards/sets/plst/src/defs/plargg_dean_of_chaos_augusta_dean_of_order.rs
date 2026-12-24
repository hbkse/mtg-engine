use crate::helpers::*;
use crate::ids::PLARGG_DEAN_OF_CHAOS_AUGUSTA_DEAN_OF_ORDER;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    CardDestination, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Plargg, Dean of Chaos: {T}, Discard a card: Draw a card.
// {4}{R}, {T}: Reveal cards from the top of your library until you reveal a nonlegendary, nonland card with mana value 3 or less. You may cast that card without paying its mana cost. Put all revealed cards not cast this way on the bottom of your library in a random order.
// // Augusta, Dean of Order: Other tapped creatures you control get +1/+0.
// Other untapped creatures you control get +0/+1.
// Whenever you attack, untap each creature you control, then tap any number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLARGG_DEAN_OF_CHAOS_AUGUSTA_DEAN_OF_ORDER,
        "Plargg, Dean of Chaos",
        "{1}{R}",
        &["Orc", "Shaman"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(vec![Cost::Tap, Cost::DiscardCard], vec![], Effect::draw(1))
            .with_text("{T}, Discard a card: Draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{R}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                // Rules 701.20a / 608.2c: every revealed card stays put
                // until the end, as `Objects::named("all revealed")`.
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library()
                        .not_type(CardType::Land)
                        .not_supertype(Supertype::Legendary)
                        .max_mana_value(3),
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    count: None,
                    choose: None,
                }.named("revealed"),
                Effect::may_cast(Objects::named("revealed"), true),
                // A card cast this way has left the library (400.7).
                Effect::PutIntoLibrary {
                    what: Objects::named("all revealed"),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("{4}{R}, {T}: Reveal cards from the top of your library until you reveal a nonlegendary, nonland card with mana value 3 or less. You may cast that card without paying its mana cost. Put all revealed cards not cast this way on the bottom of your library in a random order."),
    )
    .with_modal_back_face(
        CardDefinition::creature(
            PLARGG_DEAN_OF_CHAOS_AUGUSTA_DEAN_OF_ORDER,
            "Augusta, Dean of Order",
            "{2}{W}",
            &["Human", "Cleric"],
            1,
            3,
        )
        .legendary()
        .with_ability(Ability::anthem(
            creatures_you_control().other().tapped(true),
            1,
            0,
        ))
        .with_ability(Ability::anthem(
            creatures_you_control().other().tapped(false),
            0,
            1,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::seq(vec![
                    Effect::Untap(Objects::Matching(creatures_you_control())),
                    Effect::choose_any_number(PlayerRef::Controller, creatures_you_control()).named("chosen"),
                    Effect::Tap(Objects::named("chosen")),
                ]),
            )
            .with_text("Whenever you attack, untap each creature you control, then tap any number of creatures you control."),
        ),
    )
}
