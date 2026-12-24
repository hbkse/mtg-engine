use crate::helpers::*;
use crate::ids::CRUEL_REALITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Cruel Reality: Enchant player
// At the beginning of enchanted player's upkeep, that player sacrifices a creature or planeswalker of their choice. If the player can't, they lose 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CRUEL_REALITY,
        "Cruel Reality",
        "{5}{B}{B}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::EnchantedPlayer),
            vec![],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(
                        creature_or_planeswalker().controlled_by(ControllerFilter::EnchantedPlayer),
                    ),
                    n: 1,
                },
                Effect::PlayerSacrifices {
                    player: PlayerRef::EnchantedPlayer,
                    filter: creature_or_planeswalker(),
                    count: Amount::Fixed(1),
                },
                lose(5, PlayerRef::EnchantedPlayer),
            ),
        )
        .with_text("At the beginning of enchanted player's upkeep, that player sacrifices a creature or planeswalker of their choice. If the player can't, they lose 5 life."),
    )
}
