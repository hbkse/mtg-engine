use crate::helpers::*;
use crate::ids::BEAMTOWN_BEATSTICK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Beamtown Beatstick: Equipped creature gets +1/+0 and has menace. (It can't be blocked except by two or more creatures.)
// Whenever equipped creature deals combat damage to a player or battle, create a Treasure token.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BEAMTOWN_BEATSTICK, "Beamtown Beatstick", "{R}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
        .with_ability(
            Ability::triggered(
                Trigger::deals_combat_damage_to_player_or_battle(ObjectFilter::attached()),
                vec![],
                Effect::create_tokens(token("mom", token_ids::TREASURE), 1),
            )
            .with_text(
                "Whenever equipped creature deals combat damage to a player or battle, create a Treasure token.",
            ),
        )
}
