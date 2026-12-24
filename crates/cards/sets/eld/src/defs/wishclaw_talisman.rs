use crate::helpers::*;
use crate::ids::WISHCLAW_TALISMAN;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wishclaw Talisman: This artifact enters with three wish counters on it. {1}, {T}, Remove a wish counter from this artifact: Search your library for a card, put it into your hand, then shuffle. An opponent gains control of this artifact. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WISHCLAW_TALISMAN, "Wishclaw Talisman", "{1}{B}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("wish"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(activated(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: named("wish"),
                    count: 1,
                },
            ],
            vec![],
            Effect::seq(vec![
                Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
                Effect::GainControl {
                    what: Objects::This,
                    player: PlayerRef::EachOpponent,
                    until_end_of_turn: false,
                },
            ]),
            false, false,
            Some(Condition::YourTurn),).with_text("{1}, {T}, Remove a wish counter from this artifact: Search your library for a card, put it into your hand, then shuffle. An opponent gains control of this artifact. Activate only during your turn."))
}
