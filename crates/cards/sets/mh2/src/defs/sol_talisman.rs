use crate::helpers::*;
use crate::ids::SOL_TALISMAN;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Sol Talisman: Suspend 3—{1} (Rather than cast this card from your hand, pay {1} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
// {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    // No mana cost (rules 202.1b, 118.6): only cast through suspend.
    CardDefinition::artifact(SOL_TALISMAN, "Sol Talisman", "")
        .suspend(3, "{1}")
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless])),
        ))
}
