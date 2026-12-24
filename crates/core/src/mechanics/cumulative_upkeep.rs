//! Cumulative upkeep (rule 702.24): a triggered ability imposing an
//! increasing cost (702.24a): "Cumulative upkeep [cost]" means "At the
//! beginning of your upkeep, if this permanent is on the battlefield, put
//! an age counter on this permanent. Then you may pay [cost] for each age
//! counter on it. If you don't, sacrifice it."
//!
//! It's built from existing pieces: an upkeep trigger with an intervening
//! "if" (603.4) that puts the age counter, then `Effect::PayOrElse` (118.12)
//! with `ResolutionCost::Times` (the cost once for each age counter on it
//! as it resolves, each instance's choices made separately, all paid or
//! none, 702.24a) whose payment is followed by `Effect::CumulativeUpkeepPaid`
//! (`GameEvent::CumulativeUpkeepPaid`: "whenever you pay this enchantment's
//! cumulative upkeep") and whose refusal is
//! `Effect::CumulativeUpkeepUnpaid` ("when a player doesn't pay this
//! enchantment's cumulative upkeep", triggering before the sacrifice, which
//! it's no part of), then sacrifices it. Each instance
//! triggers separately and counts every age counter (702.24b). The cost is
//! any `ResolutionCost` `Times` multiplies: mana ({S}, a hybrid "{W} or
//! {U}"), life, discards, sacrifices, or an action (`Perform`: "an
//! opponent gains 1 life", "add {R}", "flip a coin").

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use crate::object::CounterKind;
use crate::target::ObjectFilter;

impl CounterKind {
    /// An age counter (rule 702.24a).
    pub fn age() -> CounterKind {
        CounterKind::Named("age".to_string())
    }
}

impl Amount {
    /// "The number of age counters on this permanent" (rule 702.24a), as it
    /// is or last existed (608.2h).
    pub fn age_counters() -> Amount {
        Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(CounterKind::age()),
        }
    }
}

/// The reminder text of cumulative upkeep (rule 702.24a).
const REMINDER: &str = "(At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)";

impl Ability {
    /// "Cumulative upkeep [mana]" (rule 702.24a): "{1}", "{S}", and "{W} or
    /// {U}" written as the hybrid "{W/U}" (each age counter's {W} or {U}
    /// chosen separately, 702.24a).
    pub fn cumulative_upkeep(mana: &str) -> Ability {
        let cost = crate::mana::ManaCost::parse(mana).expect("a mana cost");
        let shown = cost
            .symbols
            .iter()
            .map(|m| match m {
                crate::mana::ManaSymbol::Hybrid(a, b) => {
                    format!("{{{}}} or {{{}}}", a.symbol(), b.symbol())
                }
                m => m.to_string(),
            })
            .collect::<String>();
        Ability::cumulative_upkeep_with(
            ResolutionCost::Mana {
                mana: cost,
                life: 0,
            },
            &format!("Cumulative upkeep {shown}"),
        )
    }

    /// Cumulative upkeep with any cost (rule 702.24a): "Cumulative
    /// upkeep—Discard a card." `keyword` is how the card states it,
    /// without the reminder text.
    pub fn cumulative_upkeep_with(cost: ResolutionCost, keyword: &str) -> Ability {
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent(),
            },
            vec![],
            Effect::Sequence(vec![
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::age(),
                    count: Amount::Fixed(1),
                },
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Times {
                        cost: Box::new(cost),
                        times: Amount::age_counters(),
                    },
                    then: Some(Box::new(Effect::CumulativeUpkeepPaid)),
                    otherwise: Some(Box::new(Effect::Sequence(vec![
                        Effect::CumulativeUpkeepUnpaid,
                        Effect::sacrifice(Objects::This),
                    ]))),
                },
            ]),
        )
        .with_text(&format!("{keyword} {REMINDER}"))
    }
}

/// `KeywordAbility::CumulativeUpkeep`: whether the ability is cumulative
/// upkeep, whatever its cost.
pub(crate) fn is_cumulative_upkeep(ability: &Ability) -> bool {
    let Ability::Triggered(t) = ability else {
        return false;
    };
    let Effect::Sequence(steps) = &t.effect else {
        return false;
    };
    steps.iter().any(|e| {
        matches!(e, Effect::PayOrElse { then: Some(then), .. }
            if **then == Effect::CumulativeUpkeepPaid)
    })
}
