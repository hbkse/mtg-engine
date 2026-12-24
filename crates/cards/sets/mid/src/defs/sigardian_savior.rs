use crate::helpers::*;
use crate::ids::SIGARDIAN_SAVIOR;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sigardian Savior: Flying
// When this creature enters, if you cast it, return up to two target creature cards with mana value 2 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGARDIAN_SAVIOR,
        "Sigardian Savior",
        "{3}{W}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![TargetSpec::object(creature_card_in_your_graveyard().max_mana_value(2))
                .up_to(Amount::Fixed(2))],
            Effect::put_onto_battlefield(Objects::EachTarget),
        )
        .with_text("When this creature enters, if you cast it, return up to two target creature cards with mana value 2 or less from your graveyard to the battlefield."),
    )
}
