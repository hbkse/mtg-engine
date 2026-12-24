use crate::ids::LOWLAND_BASILISK;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Lowland Basilisk: Whenever this creature deals damage to a creature, destroy that creature at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOWLAND_BASILISK,
        "Lowland Basilisk",
        "{2}{G}",
        &["Basilisk"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Creature,
            ),
            vec![],
            Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
        )
        .with_text("Whenever this creature deals damage to a creature, destroy that creature at end of combat."),
    )
}
