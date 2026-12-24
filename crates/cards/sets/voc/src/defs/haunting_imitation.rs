use crate::helpers::*;
use crate::ids::HAUNTING_IMITATION;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Haunting Imitation: Each player reveals the top card of their library. For each creature card revealed this way, create a token that's a copy of that card, except it's 1/1, it's a Spirit in addition to its other types, and it has flying. If no creature cards were revealed this way, return Haunting Imitation to its owner's hand.
pub fn card() -> CardDefinition {
    let creatures = || {
        ObjectFilter::card_in_library()
            .with_type(CardType::Creature)
            .among(Objects::named("revealed"))
    };
    CardDefinition::sorcery(HAUNTING_IMITATION, "Haunting Imitation", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            // The ruling: the cards stay on top of their owners' libraries.
            Effect::call(
                "revealed",
                Objects::TopOfLibrary {
                    of: PlayerRef::EachPlayer,
                    count: Box::new(Amount::Fixed(1)),
                },
            ),
            Effect::Reveal(Objects::named("revealed")),
            Effect::If {
                condition: one_exists(creatures()),
                then: Box::new(token_copy(
                    Objects::Matching(creatures()),
                    CopyExceptions {
                        power_toughness: Some((1, 1)),
                        add_subtypes: strings(&["Spirit"]),
                        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                        ..Default::default()
                    },
                )),
                // Rule 608.2n: it goes there as it resolves, never to the graveyard.
                otherwise: Some(Box::new(Effect::ReturnToHand(Objects::This))),
            },
        ]),
    )
}
