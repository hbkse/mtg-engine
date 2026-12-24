//! Echo (rule 702.30): a triggered ability (702.30a): "Echo [cost]" means
//! "At the beginning of your upkeep, if this permanent came under your
//! control since the beginning of your last upkeep, sacrifice it unless you
//! pay [cost]."
//!
//! It's built from existing pieces: an upkeep trigger with an intervening
//! "if" (603.4) over the events since "your last upkeep"
//! (`Window::SinceYourLastUpkeep`, 503.1: it entered the battlefield or its
//! control changed; at your upkeep you control it, so either is it coming
//! under your control), and `Effect::PayOrElse` (118.12) whose payment is
//! followed by `Effect::EchoPaid` (`GameEvent::EchoPaid`: "when this
//! creature's echo cost is paid", a separate triggered ability) and whose
//! refusal sacrifices it. The cost is any `ResolutionCost`: mana, an {X}
//! computed as it resolves, or a non-mana cost ("Echo—Discard a card").

use crate::ability::{Ability, Trigger};
use crate::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use crate::event::{EventFilter, EventKind, Window};
use crate::target::{FilterZone, ObjectFilter};

/// The reminder text of echo (rule 702.30a).
const REMINDER: &str = "(At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)";

impl Ability {
    /// "Echo [mana]" (rule 702.30a).
    pub fn echo(mana: &str) -> Ability {
        let cost = crate::mana::ManaCost::parse(mana).expect("a mana cost");
        Ability::echo_with(
            ResolutionCost::Mana {
                mana: cost,
                life: 0,
            },
            &format!("Echo {mana}"),
        )
    }

    /// Echo with any cost (rule 702.30a): "Echo—Discard a card.", or "This
    /// creature has echo {X}, where X is your life total." (an {X} computed
    /// as it resolves, `ResolutionCost::ManaAmount`). `keyword` is how the
    /// card states it, without the reminder text.
    pub fn echo_with(cost: ResolutionCost, keyword: &str) -> Ability {
        let this = || ObjectFilter::attached_self();
        let came = |filter: EventFilter| Condition::Happened {
            event: filter,
            window: Window::SinceYourLastUpkeep,
        };
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Any(vec![
                came(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Battlefield)
                        .object(this()),
                ),
                came(EventFilter::new(EventKind::ControlChanged).object(this())),
            ]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost,
                then: Some(Box::new(Effect::EchoPaid)),
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text(&format!("{keyword} {REMINDER}"))
    }
}
