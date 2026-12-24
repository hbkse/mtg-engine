use crate::ids::HIGHCLIFF_FELIDAR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Highcliff Felidar: Vigilance
// When this creature enters, for each opponent, choose a creature with the greatest power among creatures that player controls. Destroy those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGHCLIFF_FELIDAR,
        "Highcliff Felidar",
        "{5}{W}{W}",
        &["Cat", "Beast"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::creature()
                        .controlled_by_that_player()
                        .greatest_power_among_its_controllers(),
                    count: Amount::Fixed(1),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::Destroy(Objects::named("chosen")),
        ]))
        .with_text("When this creature enters, for each opponent, choose a creature with the greatest power among creatures that player controls. Destroy those creatures."),
    )
}
