use crate::helpers::*;
use crate::ids::LOTUS_BLOOM;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Lotus Bloom: Suspend 3—{0} (Rather than cast this card from your hand, pay {0} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
// {T}, Sacrifice this artifact: Add three mana of any one color.
pub fn card() -> CardDefinition {
    // No mana cost (rules 202.1b, 118.6): only cast through suspend.
    CardDefinition::artifact(LOTUS_BLOOM, "Lotus Bloom", "")
        .suspend(3, "{0}")
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 3,
            }),
        ))
}
