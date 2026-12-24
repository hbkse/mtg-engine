use crate::helpers::*;
use crate::ids::GUILDPACT_INFORMANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Guildpact Informant: Flying
// Whenever this creature deals combat damage to a player or planeswalker, proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUILDPACT_INFORMANT,
        "Guildpact Informant",
        "{2}{U}",
        &["Faerie", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            combat_damage_to_player_or_planeswalker(ObjectFilter::attached_self()),
            vec![],
            Effect::Proliferate,
        )
        .with_text("Whenever this creature deals combat damage to a player or planeswalker, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
    )
}
