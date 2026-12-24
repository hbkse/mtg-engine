use crate::helpers::*;
use crate::ids::MINDSTAB;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mindstab: Target player discards three cards.
// Suspend 4—{B} (Rather than cast this card from your hand, you may pay {B} and exile it with four time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MINDSTAB, "Mindstab", "{5}{B}")
        .spell(
            vec![TargetSpec::player()],
            discard_for(3, PlayerRef::Target(0)),
        )
        .suspend(4, "{B}")
}
