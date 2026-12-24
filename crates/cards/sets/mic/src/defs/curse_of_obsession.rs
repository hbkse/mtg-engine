use crate::ids::CURSE_OF_OBSESSION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::turn::Step;

// Curse of Obsession: Enchant player
// At the beginning of enchanted player's draw step, that player draws two additional cards.
// At the beginning of enchanted player's end step, that player discards their hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_OBSESSION,
        "Curse of Obsession",
        "{4}{R}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Draw, PlayerRef::EnchantedPlayer),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::EnchantedPlayer,
                count: Amount::Fixed(2),
            },
        )
        .with_text("At the beginning of enchanted player's draw step, that player draws two additional cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::End, PlayerRef::EnchantedPlayer),
            vec![],
            Effect::Discard {
                player: PlayerRef::EnchantedPlayer,
                count: None,
            },
        )
        .with_text("At the beginning of enchanted player's end step, that player discards their hand."),
    )
}
