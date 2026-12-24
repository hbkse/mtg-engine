use crate::helpers::*;
use crate::ids::CORRUPT_OFFICIAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Corrupt Official: {2}{B}: Regenerate this creature.
// Whenever this creature becomes blocked, defending player discards a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORRUPT_OFFICIAL,
        "Corrupt Official",
        "{4}{B}",
        &["Human", "Minion"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{2}{B}: Regenerate this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::DiscardAtRandom {
                player: PlayerRef::DefendingPlayer,
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever this creature becomes blocked, defending player discards a card at random.",
        ),
    )
}
