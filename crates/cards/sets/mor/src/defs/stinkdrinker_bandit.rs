use crate::ids::STINKDRINKER_BANDIT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stinkdrinker Bandit: Prowl {1}{B} (You may cast this for its prowl cost if you dealt combat damage to a player this turn with a Goblin or Rogue.)
// Whenever a Rogue you control attacks and isn't blocked, it gets +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STINKDRINKER_BANDIT,
        "Stinkdrinker Bandit",
        "{3}{B}",
        &["Goblin", "Rogue"],
        2,
        1,
    )
    .with_ability(Ability::prowl("{1}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(
                ObjectFilter::creature().subtype("Rogue").you_control(),
            ),
            vec![],
            Effect::pump(Objects::Triggering, 2, 1),
        )
        .with_text("Whenever a Rogue you control attacks and isn't blocked, it gets +2/+1 until end of turn."),
    )
}
