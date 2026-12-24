use crate::helpers::*;
use crate::ids::JADDI_LIFESTRIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Jaddi Lifestrider: When this creature enters, you may tap any number of untapped creatures you control. You gain 2 life for each creature tapped this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JADDI_LIFESTRIDER,
        "Jaddi Lifestrider",
        "{4}{G}",
        &["Elemental"],
        2,
        8,
    )
    .with_ability(
        // Chosen as it resolves (ruling); itself included.
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_any_number(
                PlayerRef::Controller,
                creatures_you_control().tapped(false),
            ).named("chosen"),
            Effect::Tap(Objects::named("chosen")),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(
                    Box::new(Amount::Aggregate {
                        over: Objects::named("chosen"),
                        what: Aggregate::Count,
                    }),
                    2,
                ),
            },
        ]))
        .with_text("When this creature enters, you may tap any number of untapped creatures you control. You gain 2 life for each creature tapped this way."),
    )
}
