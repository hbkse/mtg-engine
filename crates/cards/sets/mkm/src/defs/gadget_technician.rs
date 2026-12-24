use crate::helpers::*;
use crate::ids::GADGET_TECHNICIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gadget Technician: When this creature enters or is turned face up, create a 1/1 colorless Thopter artifact creature token with flying.
// Disguise {U/R}{U/R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GADGET_TECHNICIAN,
        "Gadget Technician",
        "{2}{U}{R}",
        &["Goblin", "Artificer"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::turned_face_up()]),
            vec![],
            Effect::create_tokens(token("mkm", token_ids::THOPTER_1_1_COLORLESS), 1),
        )
        .with_text("When this creature enters or is turned face up, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
    .with_ability(Ability::disguise("{U/R}{U/R}"))
}
