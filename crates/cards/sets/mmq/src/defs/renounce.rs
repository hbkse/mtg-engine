use crate::ids::RENOUNCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Renounce: Sacrifice any number of permanents. You gain 2 life for each permanent sacrificed this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RENOUNCE, "Renounce", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 107.1c / 701.21a: any number, and only your own.
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::permanent().you_control(),
                count: Amount::Fixed(i32::MAX),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(Box::new(Amount::named("sacrificed")), 2),
            },
        ]),
    )
}
