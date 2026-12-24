use crate::ids::NIV_MIZZET_THE_FIREMIND;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Niv-Mizzet, the Firemind: Flying
// Whenever you draw a card, Niv-Mizzet deals 1 damage to any target.
// {T}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIV_MIZZET_THE_FIREMIND,
        "Niv-Mizzet, the Firemind",
        "{2}{U}{U}{R}{R}",
        &["Dragon", "Wizard"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever you draw a card, Niv-Mizzet deals 1 damage to any target."),
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::draw(1)).with_text("{T}: Draw a card."),
    )
}
