use crate::ids::RIGHTEOUS_FURY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Righteous Fury: Destroy all tapped creatures. You gain 2 life for each creature destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RIGHTEOUS_FURY, "Righteous Fury", "{4}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().tapped(true)))
                .named("destroyed"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(Box::new(Amount::named("destroyed")), 2),
            },
        ]),
    )
}
