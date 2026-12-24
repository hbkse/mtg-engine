use crate::helpers::*;
use crate::ids::VOLCANIC_SPRAY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Volcanic Spray: Volcanic Spray deals 1 damage to each creature without flying and each player.
// Flashback {1}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOLCANIC_SPRAY, "Volcanic Spray", "{1}{R}")
        .spell(
            vec![],
            damage_each_creature_and_player(
                ObjectFilter::creature().without_keyword(Keyword::Flying),
                1,
            ),
        )
        .with_ability(Ability::flashback("{1}{R}"))
}
