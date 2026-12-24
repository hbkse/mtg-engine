use crate::helpers::discard;
use crate::ids::STEAMCORE_SCHOLAR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Steamcore Scholar: Flying, vigilance
// When this creature enters, draw two cards. Then discard two cards unless you discard an instant or sorcery card or a creature card with flying.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand();
    CardDefinition::creature(STEAMCORE_SCHOLAR, "Steamcore Scholar", "{2}{U}", &["Weird", "Detective"], 2, 2)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::draw(2),
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::DiscardMatching {
                        filter: hand().any_of(vec![
                            hand().any_type(&[CardType::Instant, CardType::Sorcery]),
                            hand().with_type(CardType::Creature).with_keyword(Keyword::Flying),
                        ]),
                    },
                    then: None,
                    otherwise: Some(Box::new(discard(2))),
                },
            ]))
            .with_text("When this creature enters, draw two cards. Then discard two cards unless you discard an instant or sorcery card or a creature card with flying."),
        )
}
