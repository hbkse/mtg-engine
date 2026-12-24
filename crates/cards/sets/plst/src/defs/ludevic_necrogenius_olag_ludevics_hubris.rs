use crate::helpers::*;
use crate::ids::LUDEVIC_NECROGENIUS_OLAG_LUDEVICS_HUBRIS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, CopyExceptions, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Together};

// Ludevic, Necrogenius: Whenever Ludevic enters or attacks, mill a card.
// {X}{U}{U}{B}{B}, Exile X creature cards from your graveyard: Transform Ludevic. X can't be 0. Activate only as a sorcery.
// // Olag, Ludevic's Hubris: As this creature transforms into Olag, Ludevic's Hubris, it becomes a copy of a creature card exiled with it, except its name is Olag, Ludevic's Hubris, it's 4/4, and it's a legendary blue and black Zombie in addition to its other colors and types. Put a number of +1/+1 counters on Olag equal to the number of creature cards exiled with it.
pub fn card() -> CardDefinition {
    let exiled_creatures = || {
        ObjectFilter::card_in_exile()
            .exiled_with_source()
            .with_type(CardType::Creature)
    };
    CardDefinition::creature(
        LUDEVIC_NECROGENIUS_OLAG_LUDEVICS_HUBRIS,
        "Ludevic, Necrogenius",
        "{U}{B}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever Ludevic enters or attacks, mill a card."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            // Rules 107.3a / 602.2b: "X can't be 0", checked with the X
            // announced.
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::X,
                n: 1,
            }),
            ..ActivatedAbility::new(
                vec![
                    mana("{X}{U}{U}{B}{B}"),
                    // Rule 607.2a: the cards are exiled with Ludevic.
                    Cost::ExileAnyNumber {
                        filter: ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .you_control(),
                        together: vec![Together::AtLeast(Amount::X), Together::AtMost(Amount::X)],
                    },
                ],
                vec![],
                Effect::Transform(Objects::This),
            )
        })
        .with_text("{X}{U}{U}{B}{B}, Exile X creature cards from your graveyard: Transform Ludevic. X can't be 0. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::creature(
            LUDEVIC_NECROGENIUS_OLAG_LUDEVICS_HUBRIS,
            "Olag, Ludevic's Hubris",
            "",
            &["Zombie"],
            4,
            4,
        )
        .legendary()
        .with_color_indicator(&[Color::Blue, Color::Black])
        // Rules 701.27i / 707.9b.
        .with_ability(Ability::as_transforms_into(Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: exiled_creatures(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }.named("chosen"),
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::named("chosen"),
                except: CopyExceptions {
                    name: Some("Olag, Ludevic's Hubris".into()),
                    power_toughness: Some((4, 4)),
                    add_supertypes: vec![Supertype::Legendary],
                    add_colors: vec![Color::Blue, Color::Black],
                    add_subtypes: vec!["Zombie".into()],
                    ..Default::default()
                },
                keep_this_ability: false,
                until_end_of_turn: false,
            },
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: count(exiled_creatures()),
            },
        ]))),
    )
}
