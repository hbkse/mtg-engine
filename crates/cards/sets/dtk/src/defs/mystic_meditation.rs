use crate::helpers::*;
use crate::ids::MYSTIC_MEDITATION;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mystic Meditation: Draw three cards. Then discard two cards unless you discard a creature card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MYSTIC_MEDITATION, "Mystic Meditation", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            // Rule 701.9a: a creature card put from hand into the graveyard this way is discarded.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::named("taken"),
                    n: 0,
                },
                discard(2),
            ),
        ]),
    )
}
