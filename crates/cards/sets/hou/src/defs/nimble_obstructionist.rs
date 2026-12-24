use crate::ids::NIMBLE_OBSTRUCTIONIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nimble Obstructionist: Flash
// Flying
// Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
// When you cycle this card, counter target activated or triggered ability you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIMBLE_OBSTRUCTIONIST, "Nimble Obstructionist", "{2}{U}", &["Bird", "Wizard"], 3, 1).with_keywords(&[Keyword::Flash, Keyword::Flying]).with_ability(Ability::cycling("{2}{U}")).with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![TargetSpec::stack_ability().opponent_controls()],
            Effect::counter(0),
        )
        .with_text("When you cycle this card, counter target activated or triggered ability you don't control."),
    )
}
