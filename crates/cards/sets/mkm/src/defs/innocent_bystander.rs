use crate::ids::INNOCENT_BYSTANDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Innocent Bystander: Whenever this creature is dealt 3 or more damage, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INNOCENT_BYSTANDER,
        "Innocent Bystander",
        "{1}{R}",
        &["Goblin", "Citizen"],
        2,
        1,
    )
    .with_ability(
        // Rule 603.2c: once for all the damage dealt to it at the same time.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::AmountAtLeast(3)),
            ),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever this creature is dealt 3 or more damage, investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")"),
    )
}
