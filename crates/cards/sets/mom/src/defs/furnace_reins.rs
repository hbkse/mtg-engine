use crate::helpers::*;
use crate::ids::FURNACE_REINS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Furnace Reins: Gain control of target creature until end of turn. Untap that creature. Until end of turn, it gains haste and "Whenever this creature deals combat damage to a player or battle, create a Treasure token." (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FURNACE_REINS, "Furnace Reins", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Haste),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::triggered(
                    Trigger::deals_combat_damage_to_player_or_battle(ObjectFilter::attached_self()),
                    vec![],
                    Effect::create_tokens(token("mom", token_ids::TREASURE), 1),
                )
                .with_text(
                    "Whenever this creature deals combat damage to a player or battle, create a Treasure token.",
                ),
            ),
        ]),
    )
}
