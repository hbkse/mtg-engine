use crate::helpers::*;
use crate::ids::MORIA_MARAUDER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::target::ObjectFilter;

// Moria Marauder: Double strike
// Whenever a Goblin or Orc you control deals combat damage to a player, exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MORIA_MARAUDER, "Moria Marauder", "{R}{R}", &["Goblin", "Warrior"], 1, 1)
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent()
                    .subtype("Goblin")
                    .subtype("Orc")
                    .you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("Whenever a Goblin or Orc you control deals combat damage to a player, exile the top card of your library. You may play that card this turn."),
    )
}
