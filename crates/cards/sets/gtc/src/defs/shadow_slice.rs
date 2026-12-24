use crate::helpers::*;
use crate::ids::SHADOW_SLICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Shadow Slice: Target opponent loses 3 life.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHADOW_SLICE, "Shadow Slice", "{4}{B}")
        .spell(vec![TargetSpec::opponent()], lose(3, PlayerRef::Target(0)))
        .cipher()
}
