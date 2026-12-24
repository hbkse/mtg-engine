use crate::helpers::*;
use crate::ids::CHANNEL;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Channel: Until end of turn, any time you could activate a mana ability,
// you may pay 1 life. If you do, add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHANNEL, "Channel", "{G}{G}").spell(
        vec![],
        // Rules 113.1b / 605.1a: a mana ability the player has until end of
        // turn, activated like any mana ability (from the command zone).
        Effect::grant_player_abilities(vec![mana_ability(
            vec![Cost::PayLife(1)],
            Effect::add_mana(ManaType::Colorless),
        )]),
    )
}
