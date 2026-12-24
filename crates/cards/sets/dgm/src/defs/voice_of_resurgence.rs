use crate::helpers::*;
use crate::ids::VOICE_OF_RESURGENCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Voice of Resurgence: Whenever an opponent casts a spell during your turn and when this creature dies, create a green and white Elemental creature token with "This token's power and toughness are each equal to the number of creatures you control."
pub fn card() -> CardDefinition {
    let text = "Whenever an opponent casts a spell during your turn and when this creature dies, create a green and white Elemental creature token with \"This token's power and toughness are each equal to the number of creatures you control.\"";
    let make = || Effect::create_tokens(token("dgm", token_ids::ELEMENTAL_X_X_WHITE_GREEN), 1);
    CardDefinition::creature(
        VOICE_OF_RESURGENCE,
        "Voice of Resurgence",
        "{G}{W}",
        &["Elemental"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            Condition::YourTurn,
            vec![],
            make(),
        )
        .with_text(text),
    )
    .with_ability(Ability::triggered(Trigger::this_dies(), vec![], make()).with_text(text))
}
