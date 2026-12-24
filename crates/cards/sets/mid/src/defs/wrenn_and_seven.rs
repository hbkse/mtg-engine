use crate::helpers::*;
use crate::ids::WRENN_AND_SEVEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Wrenn and Seven: +1: Reveal the top four cards of your library. Put all land cards revealed this way into your hand and the rest into your graveyard.
// 0: Put any number of land cards from your hand onto the battlefield tapped.
// −3: Create a green Treefolk creature token with reach and "This token's power and toughness are each equal to the number of lands you control."
// −8: Return all permanent cards from your graveyard to your hand. You get an emblem with "You have no maximum hand size."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(WRENN_AND_SEVEN, "Wrenn and Seven", "{3}{G}{G}", "Wrenn", 5)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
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
                        min: u32::MAX,
                        max: u32::MAX,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Graveyard,
                        together: vec![],
                    },
                ]),
            )
            .with_text("+1: Reveal the top four cards of your library. Put all land cards revealed this way into your hand and the rest into your graveyard."),
        )
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("0: Put any number of land cards from your hand onto the battlefield tapped."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::create_tokens(token("mid", token_ids::TREEFOLK_X_X_GREEN_REACH_THIS_CREATURES_POWER), 1),
            )
            .with_text("−3: Create a green Treefolk creature token with reach and \"This token's power and toughness are each equal to the number of lands you control.\""),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Matching(
                        permanent_card(FilterZone::Graveyard).you_own(),
                    )),
                    Effect::CreateEmblem {
                        player: PlayerRef::Controller,
                        abilities: vec![Ability::Static(StaticAbility::NoMaximumHandSize)],
                    },
                ]),
            )
            .with_text("−8: Return all permanent cards from your graveyard to your hand. You get an emblem with \"You have no maximum hand size.\""),
        )
}
