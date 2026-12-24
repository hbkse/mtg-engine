use crate::ids::CURSE_OF_THE_PIERCED_HEART;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::turn::Step;

// Curse of the Pierced Heart: Enchant player
// At the beginning of enchanted player's upkeep, this Aura deals 1 damage to that player or a planeswalker that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_THE_PIERCED_HEART,
        "Curse of the Pierced Heart",
        "{1}{R}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::EnchantedPlayer),
            vec![],
            // Rules 608.2d / 120.1: its controller chooses as it resolves.
            Effect::DealDamageToPlayerOrPlaneswalker {
                from: Objects::This,
                player: PlayerRef::EnchantedPlayer,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of enchanted player's upkeep, this Aura deals 1 damage to that player or a planeswalker that player controls."),
    )
}
