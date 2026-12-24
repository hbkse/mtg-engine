use crate::ids::MOB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mob: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOB, "Mob", "{4}{B}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
