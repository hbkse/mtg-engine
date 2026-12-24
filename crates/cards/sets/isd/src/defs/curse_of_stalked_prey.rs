use crate::helpers::*;
use crate::ids::CURSE_OF_STALKED_PREY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Curse of Stalked Prey: Enchant player
// Whenever a creature deals combat damage to enchanted player, put a +1/+1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_STALKED_PREY,
        "Curse of Stalked Prey",
        "{1}{R}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer))
                    .with(EventPredicate::Combat(true))
                    .source(ObjectFilter::creature()),
            ),
            vec![],
            plus_one(Objects::Triggering, 1),
        )
        .with_text("Whenever a creature deals combat damage to enchanted player, put a +1/+1 counter on that creature."),
    )
}
