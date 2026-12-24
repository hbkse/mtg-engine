use crate::helpers::*;
use crate::ids::ETERNITY_VESSEL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Eternity Vessel: This artifact enters with X charge counters on it, where X is your life total.
// Landfall — Whenever a land you control enters, you may have your life total become the number of charge counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ETERNITY_VESSEL, "Eternity Vessel", "{6}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::LifeOf(PlayerRef::Controller),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::SetLifeTotal {
                        player: PlayerRef::Controller,
                        amount: charge_counters(),
                    }),
                },
            )
            .with_text("Landfall — Whenever a land you control enters, you may have your life total become the number of charge counters on this artifact."),
        )
}
