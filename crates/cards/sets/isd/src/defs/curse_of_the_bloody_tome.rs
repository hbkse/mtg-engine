use crate::ids::CURSE_OF_THE_BLOODY_TOME;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::turn::Step;

// Curse of the Bloody Tome: Enchant player
// At the beginning of enchanted player's upkeep, that player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_THE_BLOODY_TOME,
        "Curse of the Bloody Tome",
        "{2}{U}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::EnchantedPlayer),
            vec![],
            Effect::Mill {
                player: PlayerRef::EnchantedPlayer,
                count: Amount::Fixed(2),
            },
        )
        .with_text("At the beginning of enchanted player's upkeep, that player mills two cards."),
    )
}
