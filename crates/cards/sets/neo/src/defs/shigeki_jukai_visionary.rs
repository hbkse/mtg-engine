use crate::helpers::*;
use crate::ids::SHIGEKI_JUKAI_VISIONARY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shigeki, Jukai Visionary: {1}{G}, {T}, Return Shigeki to its owner's hand: Reveal the top four cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest into your graveyard.
// Channel — {X}{X}{G}{G}, Discard this card: Return X target nonlegendary cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIGEKI_JUKAI_VISIONARY,
        "Shigeki, Jukai Visionary",
        "{1}{G}",
        &["Snake", "Druid"],
        1,
        3,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap, Cost::ReturnThisToHand],
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(4)),
                }),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                },
            ]),
        )
        .with_text("{1}{G}, {T}, Return Shigeki to its owner's hand: Reveal the top four cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest into your graveyard."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}{X}{G}{G}"), Cost::DiscardThis],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .not_supertype(Supertype::Legendary),
            )
            .exactly(Amount::X)],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_text("Channel — {X}{X}{G}{G}, Discard this card: Return X target nonlegendary cards from your graveyard to your hand."),
    )
}
