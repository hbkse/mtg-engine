use crate::helpers::*;
use crate::ids::SPAWNWRITHE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Spawnwrithe: Trample
// Whenever this creature deals combat damage to a player, create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPAWNWRITHE, "Spawnwrithe", "{2}{G}", &["Elemental"], 2, 2)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                token_copy(Objects::This, CopyExceptions::default()),
            )
            .with_text("Whenever this creature deals combat damage to a player, create a token that's a copy of this creature."),
        )
}
