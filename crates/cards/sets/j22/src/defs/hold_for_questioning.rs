use crate::helpers::*;
use crate::ids::HOLD_FOR_QUESTIONING;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hold for Questioning: Enchant creature or planeswalker
// When this Aura enters, tap enchanted permanent and investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Enchanted permanent doesn't untap during its controller's untap step and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HOLD_FOR_QUESTIONING,
        "Hold for Questioning",
        "{3}{U}",
        creature_or_planeswalker(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![Effect::Tap(Objects::Attached), create_clue()]),
        )
        .with_text("When this Aura enters, tap enchanted permanent and investigate."),
    )
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    // Mana and loyalty abilities included (rule 602.5).
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::attached(),
    )))
}
