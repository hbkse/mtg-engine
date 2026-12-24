use crate::helpers::*;
use crate::ids::RUSH_OF_BATTLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Rush of Battle: Creatures you control get +2/+1 until end of turn. Warrior creatures you control gain lifelink until end of turn. (Damage dealt by those Warriors also causes their controller to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUSH_OF_BATTLE, "Rush of Battle", "{3}{W}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(2, 1),
            // Rule 611.2c: only the Warriors there as it resolves.
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().subtype("Warrior")),
                Keyword::Lifelink,
            ),
        ]),
    )
}
