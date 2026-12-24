use crate::helpers::*;
use crate::ids::GASTAL_THRILLROLLER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Gastal Thrillroller: Trample, haste
// When this Vehicle enters, it becomes an artifact creature until end of turn.
// Crew 2
// {2}{R}, Discard a card: Return this card from your graveyard to the battlefield with a finality counter on it. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GASTAL_THRILLROLLER, "Gastal Thrillroller", "{2}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 2)
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                becomes_artifact_creature(Objects::This, true),
            )
            .with_text("When this Vehicle enters, it becomes an artifact creature until end of turn."),
        )
        .with_ability(Ability::crew(2))
        .with_ability(
            from_graveyard(
                vec![mana("{2}{R}"), Cost::DiscardCard],
                vec![],
                return_with_finality_counter(),
                true,
            )
            .with_text("{2}{R}, Discard a card: Return this card from your graveyard to the battlefield with a finality counter on it. Activate only as a sorcery."),
        )
}
