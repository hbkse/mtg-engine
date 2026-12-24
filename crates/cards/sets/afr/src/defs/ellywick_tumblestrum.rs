use crate::helpers::*;
use crate::ids::ELLYWICK_TUMBLESTRUM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ellywick Tumblestrum: +1: Venture into the dungeon. (Enter the first room or advance to the next room.)
// −2: Look at the top six cards of your library. You may reveal a creature card from among them and put it into your hand. If it's legendary, you gain 3 life. Put the rest on the bottom of your library in a random order.
// −7: You get an emblem with "Creatures you control have trample and haste and get +2/+2 for each differently named dungeon you've completed."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ELLYWICK_TUMBLESTRUM,
        "Ellywick Tumblestrum",
        "{2}{G}{G}",
        "Ellywick",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(1, vec![], Effect::venture())
            .with_text("+1: Venture into the dungeon."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("taken"),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .supertype(Supertype::Legendary),
                    },
                    Effect::gain_life(3),
                ),
            ]),
        )
        .with_text("−2: Look at the top six cards of your library. You may reveal a creature card from among them and put it into your hand. If it's legendary, you gain 3 life. Put the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![
                    Ability::grant(creatures_you_control(), Keyword::Trample),
                    Ability::grant(creatures_you_control(), Keyword::Haste),
                    // Rule 309.7: "for each differently named dungeon you've completed".
                    Ability::Static(mtg_engine_core::ability::StaticAbility::ModifyPowerToughness {
                        filter: creatures_you_control(),
                        power: Amount::Scaled(Box::new(Amount::DifferentDungeonsCompleted), 2),
                        toughness: Amount::Scaled(Box::new(Amount::DifferentDungeonsCompleted), 2),
                    }),
                ],
            },
        )
        .with_text("−7: You get an emblem with \"Creatures you control have trample and haste and get +2/+2 for each differently named dungeon you've completed.\""),
    )
}
