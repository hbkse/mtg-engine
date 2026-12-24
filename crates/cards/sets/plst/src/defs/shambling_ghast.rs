use crate::helpers::{opponents_creature, token};
use crate::ids::SHAMBLING_GHAST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Shambling Ghast: When this creature dies, choose one —
// • Target creature an opponent controls gets -1/-1 until end of turn.
// • Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHAMBLING_GHAST, "Shambling Ghast", "{B}", &["Zombie"], 1, 1).with_ability(
        Ability::triggered_modal(
            Trigger::this_dies(),
            None,
            vec![
                (
                    vec![TargetSpec::object(opponents_creature())],
                    Effect::pump(0, -1, -1),
                ),
                (vec![], Effect::create_tokens(token("afr", token_ids::TREASURE), 1)),
            ],
            false,
        )
        .with_text("When this creature dies, choose one —\n• Target creature an opponent controls gets -1/-1 until end of turn.\n• Create a Treasure token."),
    )
}
