use crate::helpers::*;
use crate::ids::GIANT_ADEPHAGE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Giant Adephage: Trample
// Whenever this creature deals combat damage to a player, create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_ADEPHAGE,
        "Giant Adephage",
        "{5}{G}{G}",
        &["Insect"],
        7,
        7,
    )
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
