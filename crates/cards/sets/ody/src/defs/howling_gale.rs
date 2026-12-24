use crate::helpers::*;
use crate::ids::HOWLING_GALE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Howling Gale: Howling Gale deals 1 damage to each creature with flying and each player.
// Flashback {1}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOWLING_GALE, "Howling Gale", "{1}{G}")
        .spell(
            vec![],
            damage_each_creature_and_player(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
                1,
            ),
        )
        .with_ability(Ability::flashback("{1}{G}"))
}
