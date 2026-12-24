use crate::ids::FLAMEBLADE_ANGEL;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Flameblade Angel: Flying
// Whenever a source an opponent controls deals damage to you or a permanent you control, you may have this creature deal 1 damage to that source's controller.
pub fn card() -> CardDefinition {
    let text = "Whenever a source an opponent controls deals damage to you or a permanent you control, you may have this creature deal 1 damage to that source's controller.";
    let opponents_source = || ObjectFilter::in_zone(FilterZone::Any).opponent_controls();
    // "That source's controller".
    let ping = |source: That| Effect::Optional {
        effect: Box::new(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::ControllerOf(source)),
            amount: Amount::Fixed(1),
        }),
    };
    CardDefinition::creature(
        FLAMEBLADE_ANGEL,
        "Flameblade Angel",
        "{4}{R}{R}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 603.2c: once per damaged object and source. A damaged
    // permanent is what the event was about, its source the other object.
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(opponents_source(), None, DamageRecipient::Player(Who::You)),
            vec![],
            ping(That::Triggering),
        )
        .with_text(text),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(opponents_source())
                    .object(ObjectFilter::permanent().you_control()),
            ),
            vec![],
            ping(That::TriggeringOther),
        )
        .with_text(text),
    )
}
