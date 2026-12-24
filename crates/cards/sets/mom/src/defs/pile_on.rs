use crate::helpers::*;
use crate::ids::PILE_ON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pile On: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Destroy target creature or planeswalker. Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PILE_ON, "Pile On", "{3}{B}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::surveil(2),
            ]),
        )
}
