use crate::ids::LIFEBANE_ZOMBIE;
use mtg_engine_core::ability::{Ability, Keyword::Intimidate, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lifebane Zombie: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// When this creature enters, target opponent reveals their hand. You choose a green or white creature card from it and exile that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIFEBANE_ZOMBIE,
        "Lifebane Zombie",
        "{1}{B}{B}",
        &["Zombie", "Warrior"],
        3,
        1,
    )
    .with_keywords(&[Intimidate])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand()
                    .with_type(Creature)
                    .color(Color::Green)
                    .color(Color::White),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("When this creature enters, target opponent reveals their hand. You choose a green or white creature card from it and exile that card."),
    )
}
