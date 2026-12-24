use crate::ids::MANA_WEB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mana Web: Whenever a land an opponent controls is tapped for mana, tap all lands that player controls that could produce any type of mana that land could produce.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::artifact(MANA_WEB, "Mana Web", "{3}").with_ability(
        // Rule 605.1b: it adds no mana, so it uses the stack.
        Ability::triggered(
            Trigger::TappedForMana(land().opponent_controls()),
            vec![],
            Effect::Tap(Objects::Matching(
                land()
                    .controlled_by(ControllerFilter::TriggeringPlayer)
                    .could_produce_type_of(Objects::Triggering),
            )),
        )
        .with_text("Whenever a land an opponent controls is tapped for mana, tap all lands that player controls that could produce any type of mana that land could produce."),
    )
}
