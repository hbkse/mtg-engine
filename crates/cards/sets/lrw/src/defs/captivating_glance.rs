use crate::ids::CAPTIVATING_GLANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Captivating Glance: Enchant creature
// At the beginning of your end step, clash with an opponent. If you win, gain control of enchanted creature. Otherwise, that player gains control of enchanted creature. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CAPTIVATING_GLANCE,
        "Captivating Glance",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::clash(),
                // "That player" is the opponent clashed with.
                Effect::if_else(
                    Condition::won_clash(),
                    Effect::GainControl {
                        what: Objects::Attached,
                        player: PlayerRef::Controller,
                        until_end_of_turn: false,
                    },
                    Effect::GainControl {
                        what: Objects::Attached,
                        player: PlayerRef::EachOpponent,
                        until_end_of_turn: false,
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your end step, clash with an opponent. If you win, gain control of enchanted creature. Otherwise, that player gains control of enchanted creature."),
    )
}
