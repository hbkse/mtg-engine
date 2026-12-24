use crate::ids::NIHILITH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Nihilith: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Suspend 7—{1}{B} (Rather than cast this card from your hand, you may pay {1}{B} and exile it with seven time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
// Whenever a card is put into an opponent's graveyard from anywhere, if this card is suspended, you may remove a time counter from this card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIHILITH, "Nihilith", "{4}{B}{B}", &["Horror"], 4, 4)
        .with_keywords(&[Keyword::Fear])
        .suspend(7, "{1}{B}")
        .with_ability(
            // Rule 603.4: an intervening "if" clause.
            Ability::triggered_in_exile(
                Trigger::On(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .token(false)
                                .owned_by(ControllerFilter::Opponent),
                        ),
                ),
                Some(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::suspended().this(),
                }),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::RemoveCounters {
                        from: Objects::This,
                        counter: CounterKind::time(),
                        count: Amount::Fixed(1),
                    }),
                },
            )
            .with_text("Whenever a card is put into an opponent's graveyard from anywhere, if this card is suspended, you may remove a time counter from this card."),
        )
}
