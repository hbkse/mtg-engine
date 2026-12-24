use crate::ids::MEMORY_SLUICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Memory Sluice: Target player mills four cards.
// Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MEMORY_SLUICE, "Memory Sluice", "{U/B}")
        .spell(
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            },
        )
        .with_ability(Ability::conspire())
}
