use crate::ids::SAVAGE_VENTMAW;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Savage Ventmaw: Flying. Whenever this creature attacks, add {R}{R}{R}{G}{G}{G}. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAVAGE_VENTMAW,
        "Savage Ventmaw",
        "{4}{R}{G}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::when_attacks(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![Red, Red, Red, Green, Green, Green]),
        restriction: None,
        rider: None,
        persistent: true,
    }).with_text("Whenever this creature attacks, add {R}{R}{R}{G}{G}{G}. Until end of turn, you don't lose this mana as steps and phases end."))
}
