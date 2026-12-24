use crate::helpers::*;
use crate::ids::LIFE_OF_THE_PARTY;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Life of the Party: First strike, trample, haste
// Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of creatures you control.
// When this creature enters, if it's not a token, each opponent creates a token that's a copy of it. The tokens are goaded for the rest of the game. (They attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIFE_OF_THE_PARTY, "Life of the Party", "{3}{R}", &["Elemental"], 0, 1)
        .with_keywords(&[Keyword::FirstStrike, Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::when_attacks(Effect::Pump {
                what: Objects::This,
                power: count(creatures_you_control()),
                toughness: Amount::Fixed(0),
            })
            .with_text("Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of creatures you control."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::in_zone(FilterZone::Any).token(false),
                },
                vec![],
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::CreateTokenCopies {
                            attached_to: None,
                            of: Objects::This,
                            count: Amount::Fixed(1),
                            extra: vec![],
                            extra_subtypes: vec![],
                            player: Some(PlayerRef::ThatPlayer),
                            except: CopyExceptions::default(),
                            tapped: false,
                        }.named("created")),
                    },
                    Effect::goaded_for(Objects::named("created"), Effect::for_the_rest_of_the_game),
                ]),
            )
            .with_text("When this creature enters, if it's not a token, each opponent creates a token that's a copy of it. The tokens are goaded for the rest of the game."),
        )
}
