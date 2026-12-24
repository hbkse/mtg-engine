use crate::helpers::*;
use crate::ids::CURSE_OF_THIRST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Curse of Thirst: Enchant player
// At the beginning of enchanted player's upkeep, this Aura deals damage to that player equal to the number of Curses attached to them.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(CURSE_OF_THIRST, "Curse of Thirst", "{4}{B}", ControllerFilter::Any)
        .with_subtypes(&["Aura", "Curse"])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins_of(Step::Upkeep, PlayerRef::EnchantedPlayer),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EnchantedPlayer),
                    amount: count(
                        ObjectFilter::permanent()
                            .subtype("Curse")
                            .with(Predicate::AttachedToPlayer(ControllerFilter::EnchantedPlayer)),
                    ),
                },
            )
            .with_text("At the beginning of enchanted player's upkeep, this Aura deals damage to that player equal to the number of Curses attached to them."),
        )
}
