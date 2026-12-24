use crate::ids::ROBBER_FLY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Robber Fly: Flying
// Whenever this creature becomes blocked, defending player discards all the cards in their hand, then draws that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROBBER_FLY, "Robber Fly", "{2}{R}", &["Insect"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::DefendingPlayer,
                        count: None,
                    }.named("discarded"),
                    Effect::DrawCards {
                        player: PlayerRef::DefendingPlayer,
                        count: Amount::named("discarded"),
                    },
                ]),
            )
            .with_text("Whenever this creature becomes blocked, defending player discards all the cards in their hand, then draws that many cards."),
        )
}
