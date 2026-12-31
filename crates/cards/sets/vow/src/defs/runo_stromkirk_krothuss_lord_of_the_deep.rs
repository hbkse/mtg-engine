use crate::helpers::*;
use crate::ids::RUNO_STROMKIRK_KROTHUSS_LORD_OF_THE_DEEP;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Runo Stromkirk: Flying
// When Runo enters, put up to one target creature card from your graveyard on top of your library.
// At the beginning of your upkeep, look at the top card of your library. You may reveal that card. If a creature card with mana value 6 or greater is revealed this way, transform Runo.
// // Krothuss, Lord of the Deep: Flying
// Whenever Krothuss attacks, create a tapped and attacking token that's a copy of another target attacking creature. If that creature is a Kraken, Leviathan, Octopus, or Serpent, create two of those tokens instead.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        RUNO_STROMKIRK_KROTHUSS_LORD_OF_THE_DEEP,
        "Runo Stromkirk",
        "{1}{U}{B}",
        &["Vampire", "Cleric"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_card_in_your_graveyard()).optional()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
        .with_text("When Runo enters, put up to one target creature card from your graveyard on top of your library."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::LookAt {
                    what: top(),
                    player: PlayerRef::Controller,
                },
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Reveal(top()),
                        Effect::when(
                            Condition::Matches {
                                what: top(),
                                filter: ObjectFilter::card_in_library()
                                    .with_type(CardType::Creature)
                                    .min_mana_value(6),
                            },
                            Effect::Transform(Objects::This),
                        ),
                    ])),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, look at the top card of your library. You may reveal that card. If a creature card with mana value 6 or greater is revealed this way, transform Runo."),
    )
    .with_back_face(
        CardDefinition::creature(
            RUNO_STROMKIRK_KROTHUSS_LORD_OF_THE_DEEP,
            "Krothuss, Lord of the Deep",
            "",
            &["Kraken", "Horror"],
            3,
            5,
        )
        .legendary()
        .with_color_indicator(&[Color::Blue, Color::Black])
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().other(),
                )],
                Effect::seq(vec![
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        tapped: true,
                        of: Objects::Target(0),
                        count: Amount::IfElse {
                            condition: Box::new(Condition::Matches {
                                what: Objects::Target(0),
                                filter: ObjectFilter::permanent()
                                    .subtype("Kraken")
                                    .subtype("Leviathan")
                                    .subtype("Octopus")
                                    .subtype("Serpent"),
                            }),
                            then: Box::new(Amount::Fixed(2)),
                            otherwise: Box::new(Amount::Fixed(1)),
                        },
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
}.named("created"),
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                ]),
            )
            .with_text("Whenever Krothuss attacks, create a tapped and attacking token that's a copy of another target attacking creature. If that creature is a Kraken, Leviathan, Octopus, or Serpent, create two of those tokens instead."),
        ),
    )
}
