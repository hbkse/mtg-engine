use crate::ids::PLUNDER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Plunder: Destroy target artifact or land.
// Suspend 4—{1}{R} (Rather than cast this card from your hand, you may pay {1}{R} and exile it with four time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLUNDER, "Plunder", "{4}{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .suspend(4, "{1}{R}")
}
