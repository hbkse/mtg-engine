use crate::helpers::*;
use crate::ids::OKO_THE_RINGLEADER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Oko, the Ringleader: At the beginning of combat on your turn, Oko becomes a copy of up to one target creature you control until end of turn, except he has hexproof.
// +1: Draw two cards. If you've committed a crime this turn, discard a card. Otherwise, discard two cards.
// −1: Create a 3/3 green Elk creature token.
// −5: For each other nonland permanent you control, create a token that's a copy of that permanent.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(OKO_THE_RINGLEADER, "Oko, the Ringleader", "{2}{G}{U}", "Oko", 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature().you_control().optional()],
                Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions {
                        add_abilities: vec![Ability::Keyword(Keyword::Hexproof)],
                        ..Default::default()
                    },
                    keep_this_ability: false,
                    until_end_of_turn: true,
                },
            )
            .with_text("At the beginning of combat on your turn, Oko becomes a copy of up to one target creature you control until end of turn, except he has hexproof."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    Effect::draw(2),
                    Effect::if_else(
                        committed_crime_this_turn(),
                        discard(1),
                        discard(2),
                    ),
                ]),
            )
            .with_text("+1: Draw two cards. If you've committed a crime this turn, discard a card. Otherwise, discard two cards."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![],
                Effect::create_tokens(token("otj", token_ids::ELK), 1),
            )
            .with_text("−1: Create a 3/3 green Elk creature token."),
        )
        .with_ability(
            Ability::loyalty(
                -5,
                vec![],
                Effect::CreateTokenCopies {
                    attached_to: None,
                    of: Objects::Matching(nonland_permanent().you_control().other()),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: false,
},
            )
            .with_text("−5: For each other nonland permanent you control, create a token that's a copy of that permanent."),
        )
}
