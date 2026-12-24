use crate::helpers::*;
use crate::ids::AYESHA_TANAKA_ARMORER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Ayesha Tanaka, Armorer: Whenever Ayesha Tanaka attacks, look at the top four cards of your library. You may put any number of artifact cards with mana value less than or equal to Ayesha Tanaka's power from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order.
// Ayesha Tanaka can't be blocked as long as defending player controls three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AYESHA_TANAKA_ARMORER,
        "Ayesha Tanaka, Armorer",
        "{3}{W}{U}",
        &["Human", "Artificer"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_attacks(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library()
                .with_type(CardType::Artifact)
                .max_mana_value_amount(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
            min: 0,
            max: u32::MAX,
            destination: CardDestination::BattlefieldTapped,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("Whenever Ayesha Tanaka attacks, look at the top four cards of your library. You may put any number of artifact cards with mana value less than or equal to Ayesha Tanaka's power from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order."),
    )
    // The defending player is its controller's opponent (two players).
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            ),
            n: 3,
        },
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
