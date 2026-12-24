use crate::ids::GLOOM_SURGEON;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Gloom Surgeon: If combat damage would be dealt to this creature, prevent that damage and exile that many cards from the top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLOOM_SURGEON, "Gloom Surgeon", "{1}{B}", &["Spirit"], 2, 1)
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: Some(ObjectFilter::attached_self()),
            from: None,
            to_player: None,
            amount: Default::default(),
            then: Some(Box::new(Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::EventAmount),
            }))),
        }))
}
