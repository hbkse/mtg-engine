use crate::ids::DARK_MATTER_MANIPULATOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dark Matter Manipulator: When this creature enters, mill three cards. This creature gets +2/+0 for every seven cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARK_MATTER_MANIPULATOR,
        "Dark Matter Manipulator",
        "{B}",
        &["Human", "Warlock"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(3),
        })
        .with_text("When this creature enters, mill three cards."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        // Rule 107.1a: "for every seven" rounds down.
        power: Amount::Scaled(
            Box::new(Amount::DividedBy {
                of: Box::new(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::card_in_graveyard().you_control()),
                    what: Aggregate::Count,
                }),
                divisor: 7,
                round_up: false,
            }),
            2,
        ),
        toughness: Amount::Fixed(0),
    }))
}
