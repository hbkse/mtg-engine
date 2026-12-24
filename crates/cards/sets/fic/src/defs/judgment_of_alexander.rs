use crate::helpers::*;
use crate::ids::JUDGMENT_OF_ALEXANDER;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef, Quantity, That,
};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Judgment of Alexander: Prevent all damage that would be dealt to you this turn by sources your opponents control. Whenever damage from a creature is prevented this way, each commander creature you control deals damage equal to its power to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JUDGMENT_OF_ALEXANDER, "Judgment of Alexander", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 615.9: whose source it is is judged as it would deal the
            // damage.
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .from_sources(ObjectFilter::in_zone(FilterZone::Any).opponent_controls())
                .effect(),
            // Rules 603.7b / 615.13: a delayed triggered ability about what
            // this spell's shield prevents.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::On(
                    EventFilter::new(EventKind::ShieldPrevented)
                        .source(ObjectFilter::in_zone(FilterZone::Any).this())
                        .object(ObjectFilter::creature()),
                ))),
                Effect::DealDamage {
                    from: Objects::Matching(creatures_you_control().commander()),
                    to: DamageTo::That(That::Triggering),
                    amount: Amount::Quantity {
                        of: Objects::DamageSource,
                        what: Quantity::Power,
                    },
                },
            ),
        ]),
    )
}
