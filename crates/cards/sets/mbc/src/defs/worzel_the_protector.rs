use crate::helpers::*;
use crate::ids::{SCRYB_SPRITES, WORZEL_THE_PROTECTOR};
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Worzel, the Protector: 0: Create a 1/1 white Cat creature token with "{T}: Put a loyalty counter on each planeswalker you control."
// −1: Look at the top six cards of your library. You may reveal a planeswalker or basic Plains card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// −8: Create ten Scryb Sprites tokens. (They're {G} 1/1 Faerie creatures with flying.)
// Worzel, the Protector can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(WORZEL_THE_PROTECTOR, "Worzel, the Protector", "{1}{W}{W}{W}", "Worzel", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(0, vec![], Effect::create_tokens(cat(), 1))
                .with_text("0: Create a 1/1 white Cat creature token with \"{T}: Put a loyalty counter on each planeswalker you control.\""),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    filter: ObjectFilter::card_in_library().any_of(vec![
                        ObjectFilter::card_in_library().with_type(CardType::Planeswalker),
                        ObjectFilter::card_in_library()
                            .supertype(Supertype::Basic)
                            .subtype("Plains"),
                    ]),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("−1: Look at the top six cards of your library. You may reveal a planeswalker or basic Plains card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![],
                Effect::CreateNamedToken {
                    player: PlayerRef::Controller,
                    card: SCRYB_SPRITES,
                    count: Amount::Fixed(10),
                },
            )
            .with_text("−8: Create ten Scryb Sprites tokens."),
        )
}

/// A 1/1 white Cat with "{T}: Put a loyalty counter on each planeswalker you
/// control."
fn cat() -> CardDefinition {
    CardDefinition::creature_token("Cat", &[Color::White], &["Cat"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            put_counters(
                Objects::Matching(planeswalkers_you_control()),
                CounterKind::Loyalty,
                1,
            ),
        )
        .with_text("{T}: Put a loyalty counter on each planeswalker you control."),
    )
}
