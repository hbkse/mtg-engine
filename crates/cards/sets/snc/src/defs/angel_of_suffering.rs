use crate::ids::ANGEL_OF_SUFFERING;
use mtg_engine_core::ability::{Ability, Keyword::*, PreventionAmount, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Angel of Suffering: Flying
// If damage would be dealt to you, prevent that damage and mill twice that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_SUFFERING,
        "Angel of Suffering",
        "{3}{B}{B}",
        &["Nightmare", "Angel"],
        5,
        3,
    )
    .with_keywords(&[Flying])
    // Rule 615.5: "that many" is the damage prevented.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: None,
        to_player: Some(Who::You),
        from: None,
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Scaled(Box::new(Amount::EventAmount), 2),
        })),
    }))
}
