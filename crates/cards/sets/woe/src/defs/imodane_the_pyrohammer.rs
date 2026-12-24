use crate::helpers::*;
use crate::ids::IMODANE_THE_PYROHAMMER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Imodane, the Pyrohammer: Whenever an instant or sorcery spell you control that targets only a single creature deals damage to that creature, Imodane deals that much damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMODANE_THE_PYROHAMMER,
        "Imodane, the Pyrohammer",
        "{2}{R}{R}",
        &["Human", "Knight"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        // Rules 115.1 / 603.2: only the damage the spell deals to its own
        // single target.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(
                        instant_or_sorcery_spell()
                            .you_control()
                            .targets_only(ObjectFilter::creature()),
                    )
                    .object(ObjectFilter::creature())
                    .with(EventPredicate::ObjectIsSourceTarget),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever an instant or sorcery spell you control that targets only a single creature deals damage to that creature, Imodane deals that much damage to each opponent."),
    )
}
