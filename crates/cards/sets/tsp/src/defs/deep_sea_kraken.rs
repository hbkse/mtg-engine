use crate::ids::DEEP_SEA_KRAKEN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Deep-Sea Kraken: This creature can't be blocked.
// Suspend 9—{2}{U} (Rather than cast this card from your hand, you may pay {2}{U} and exile it with nine time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
// Whenever an opponent casts a spell, if this card is suspended, remove a time counter from it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEP_SEA_KRAKEN,
        "Deep-Sea Kraken",
        "{7}{U}{U}{U}",
        &["Kraken"],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .suspend(9, "{2}{U}")
    .with_ability(
        // Works while it's in exile (rule 113.6k); an intervening "if" (603.4).
        Ability::triggered_in_exile(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::suspended(),
            }),
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::time(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever an opponent casts a spell, if this card is suspended, remove a time counter from it."),
    )
}
