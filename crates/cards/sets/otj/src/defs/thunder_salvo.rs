use crate::ids::THUNDER_SALVO;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thunder Salvo: Thunder Salvo deals X damage to target creature, where X is 2 plus the number of other spells you've cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THUNDER_SALVO, "Thunder Salvo", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            // "Other" spells: every spell cast this turn but this one (a
            // copy wasn't cast, 707.10, so for it the original counts).
            amount: Amount::Plus(
                Box::new(Amount::CountEvents {
                    event: EventFilter::cast(Who::You, ObjectFilter::spell().other()),
                    window: Window::ThisTurn,
                }),
                2,
            ),
        },
    )
}
