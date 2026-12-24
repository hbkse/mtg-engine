use crate::helpers::*;
use crate::ids::SOKKA_LATERAL_STRATEGIST;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sokka, Lateral Strategist: Vigilance
// Whenever Sokka and at least one other creature attack, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOKKA_LATERAL_STRATEGIST,
        "Sokka, Lateral Strategist",
        "{1}{W/U}{W/U}",
        &["Human", "Warrior", "Ally"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        // Rule 603.2: the other attacker is checked as Sokka attacks.
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: control_at_least(ObjectFilter::creature().attacking().other(), 1),
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever Sokka and at least one other creature attack, draw a card."),
    )
}
