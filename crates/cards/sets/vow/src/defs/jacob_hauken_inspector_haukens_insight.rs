use crate::helpers::*;
use crate::ids::JACOB_HAUKEN_INSPECTOR_HAUKENS_INSIGHT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// Rules 406.3 / 607.2a: the cards are exiled face down with this
/// permanent (607.1b: the abilities of both faces are linked), and its
/// controller may look at them while they remain exiled.
fn exile_face_down_and_look(what: Objects) -> Vec<Effect> {
    vec![
        Effect::ExileFaceDownWithSource(what).named("exiled"),
        Effect::MayLookWhileExiled {
            what: Objects::named("exiled"),
            player: PlayerRef::Controller,
        },
    ]
}

// Jacob Hauken, Inspector: {T}: Draw a card, then exile a card from your hand face down. You may look at that card for as long as it remains exiled. You may pay {4}{U}{U}. If you do, transform Jacob Hauken.
// // Hauken's Insight: At the beginning of your upkeep, exile the top card of your library face down. You may look at that card for as long as it remains exiled.
// Once during each of your turns, you may play a land or cast a spell from among the cards exiled with this permanent without paying its mana cost.
pub fn card() -> CardDefinition {
    let mut tap = vec![
        Effect::draw(1),
        Effect::choose_objects(
            PlayerRef::Controller,
            ObjectFilter::card_in_hand().you_control(),
            1,
        )
        .named("chosen"),
    ];
    tap.extend(exile_face_down_and_look(Objects::named("chosen")));
    tap.push(Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::Mana {
            mana: cost("{4}{U}{U}"),
            life: 0,
        },
        then: Some(Box::new(Effect::Transform(Objects::This))),
        otherwise: None,
    });
    CardDefinition::creature(
        JACOB_HAUKEN_INSPECTOR_HAUKENS_INSIGHT,
        "Jacob Hauken, Inspector",
        "{1}{U}",
        &["Human", "Advisor"],
        0,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::seq(tap))
            .with_text("{T}: Draw a card, then exile a card from your hand face down. You may look at that card for as long as it remains exiled. You may pay {4}{U}{U}. If you do, transform Jacob Hauken."),
    )
    .with_back_face(
        CardDefinition::enchantment(
            JACOB_HAUKEN_INSPECTOR_HAUKENS_INSIGHT,
            "Hauken's Insight",
            "",
        )
        .legendary()
        .with_color_indicator(&[Color::Blue])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(exile_face_down_and_look(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })),
            )
            .with_text("At the beginning of your upkeep, exile the top card of your library face down. You may look at that card for as long as it remains exiled."),
        )
        // Rules 601.3 / 118.9 / 305.1.
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            filter: ObjectFilter::card_in_exile().exiled_with_source(),
            cast_only: false,
            free: true,
            once_per_type: false,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::PermissionUnusedThisTurn,
            ])),
            additional_costs: vec![],
            life_for_mana_value: false,
            exiled_instead_of_graveyard: false,
        })),
    )
}
