use crate::helpers::*;
use crate::ids::GARRUK_SAVAGE_HERALD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Garruk, Savage Herald: +1: Reveal the top card of your library. If it's a creature card, put it into your hand. Otherwise, put it on the bottom of your library.
// −2: Target creature you control deals damage equal to its power to another target creature.
// −7: Until end of turn, creatures you control gain "You may have this creature assign its combat damage as though it weren't blocked."
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::planeswalker(
        GARRUK_SAVAGE_HERALD,
        "Garruk, Savage Herald",
        "{4}{G}{G}",
        "Garruk",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    },
                    Effect::ReturnToHand(top()),
                    Effect::PutIntoLibrary {
                        what: top(),
                        position: LibraryPosition::Bottom,
                    },
                ),
            ]),
        )
        .with_text("+1: Reveal the top card of your library. If it's a creature card, put it into your hand. Otherwise, put it on the bottom of your library."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
            ],
            deals_its(0, 1, Quantity::Power),
        )
        .with_text("−2: Target creature you control deals damage equal to its power to another target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::gain_ability(
                Objects::Matching(creatures_you_control()),
                assigns_damage_as_though_unblocked(),
            ),
        )
        .with_text("−7: Until end of turn, creatures you control gain \"You may have this creature assign its combat damage as though it weren't blocked.\""),
    )
}
