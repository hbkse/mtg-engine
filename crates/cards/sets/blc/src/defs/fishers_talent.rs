use crate::helpers::*;
use crate::ids::FISHERS_TALENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fisher's Talent: (Gain the next level as a sorcery to add its ability.)
// At the beginning of your upkeep, look at the top card of your library. You may reveal it if it's a land card. Create a 1/1 blue Fish creature token if you revealed it this way. Then draw a card.
// {G}{U}: Level 2
// If you would create a Fish token, create a 3/3 blue Shark creature token instead.
// {2}{G}{U}: Level 3
// If you would create a Shark token, create an 8/8 blue Octopus creature token instead.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    // Rule 614.1a: the token's characteristics are replaced; the rest of
    // what the effect says of it still applies.
    let instead = |subtype: &str, id| {
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::Any,
                what: Some(ObjectFilter::permanent().you_own().subtype(subtype)),
            },
            instead: Instead::CreateTokens(Box::new(token("blc", id))),
        })
    };
    CardDefinition::class(FISHERS_TALENT, "Fisher's Talent", "{2}{G}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::LookAt {
                        what: top(),
                        player: PlayerRef::Controller,
                    },
                    Effect::when(
                        Condition::Matches {
                            what: top(),
                            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                        },
                        Effect::Optional {
                            effect: Box::new(Effect::seq(vec![
                                Effect::Reveal(top()),
                                Effect::create_tokens(token("blc", token_ids::FISH_1_1_BLUE), 1),
                            ])),
                        },
                    ),
                    Effect::draw(1),
                ]),
            )
            .with_text("At the beginning of your upkeep, look at the top card of your library. You may reveal it if it's a land card. Create a 1/1 blue Fish creature token if you revealed it this way. Then draw a card."),
        )
        .class_level(2, "{G}{U}", vec![instead("Fish", token_ids::SHARK_3_3_BLUE)])
        .class_level(3, "{2}{G}{U}", vec![instead("Shark", token_ids::OCTOPUS)])
}
