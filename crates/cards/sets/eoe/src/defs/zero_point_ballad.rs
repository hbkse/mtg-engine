use crate::ids::ZERO_POINT_BALLAD;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Zero Point Ballad: Destroy all creatures with toughness X or less. You lose X life. If X is 6 or more, return a creature card put into a graveyard this way to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ZERO_POINT_BALLAD, "Zero Point Ballad", "{X}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().max_toughness_amount(Amount::X),
            ))
            .named("destroyed"),
            // The card is chosen before the life loss, while the destroyed
            // cards are still the last moved objects; nothing observable
            // happens in between (rule 608.2c).
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 6,
                },
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .among(Objects::named("destroyed")),
                    1,
                ),
            )
            .named("chosen"),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 6,
                },
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ),
        ]),
    )
}
