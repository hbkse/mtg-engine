use crate::helpers::*;
use crate::ids::{GIANT_BADGER, GREENSLEEVES};
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;

// Greensleeves: +2: Create a Giant Badger token. (It's a {1}{G}{G} 2/2 Badger creature with "Whenever this token blocks, it gets +2/+2 until end of turn.")
// −3: Mill three cards. Put all permanent cards from among them into your hand.
// −8: Until end of turn, creatures you control have base power and toughness 8/8 and gain trample.
// Greensleeves can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(GREENSLEEVES, "Greensleeves", "{4}{G}{G}", "Greensleeves", 5)
        .legendary()
        .with_ability(
            Ability::loyalty(
                2,
                vec![],
                Effect::CreateNamedToken {
                    player: PlayerRef::Controller,
                    card: GIANT_BADGER,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("+2: Create a Giant Badger token."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(3),
                    }
                    .named("milled"),
                    // Rule 701.17c: wherever they went.
                    Effect::ReturnToHand(Objects::Matching(
                        permanent_card(FilterZone::Any).among(Objects::named("milled")),
                    )),
                ]),
            )
            .with_text("−3: Mill three cards. Put all permanent cards from among them into your hand."),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![],
                Effect::seq(vec![
                    Effect::set_base_power_toughness(
                        Objects::Matching(creatures_you_control()),
                        Amount::Fixed(8),
                        Amount::Fixed(8),
                        true,
                    ),
                    Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
                ]),
            )
            .with_text("−8: Until end of turn, creatures you control have base power and toughness 8/8 and gain trample."),
        )
}
