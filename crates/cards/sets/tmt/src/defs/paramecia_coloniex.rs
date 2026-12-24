use crate::helpers::*;
use crate::ids::PARAMECIA_COLONIEX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Paramecia Coloniex: When this creature enters, mill three cards. (Put the top three cards of your library into your graveyard.)
// When this creature dies, you may exile it. When you do, put target creature card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARAMECIA_COLONIEX,
        "Paramecia Coloniex",
        "{1}{B}",
        &["Zombie", "Worm"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
        )
        .with_text("When this creature enters, mill three cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    // Rule 603.12: "when you do", only if it was exiled.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("exiled"),
                            n: 1,
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(creature_card_in_your_graveyard())],
                            effect: Box::new(Effect::PutIntoLibrary {
                                what: Objects::Target(0),
                                position: LibraryPosition::Top,
                            }),
                        },
                    ),
                ])),
            },
        )
        .with_text("When this creature dies, you may exile it. When you do, put target creature card from your graveyard on top of your library."),
    )
}
