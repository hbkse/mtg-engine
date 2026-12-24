use crate::helpers::*;
use crate::ids::DIVERSION_SPECIALIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::target::ObjectFilter;

// Diversion Specialist: Menace (This creature can't be blocked except by two or more creatures.)
// {1}, Sacrifice another creature or enchantment: Exile the top card of your library. You may play it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIVERSION_SPECIALIST,
        "Diversion Specialist",
        "{3}{R}",
        &["Human", "Warrior"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Enchantment])
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("{1}, Sacrifice another creature or enchantment: Exile the top card of your library. You may play it this turn."),
    )
}
