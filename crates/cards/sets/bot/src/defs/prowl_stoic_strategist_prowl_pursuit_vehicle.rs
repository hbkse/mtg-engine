use crate::helpers::*;
use crate::ids::PROWL_STOIC_STRATEGIST_PROWL_PURSUIT_VEHICLE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Prowl, Stoic Strategist: More Than Meets the Eye {2}{W} (You may cast this card converted for {2}{W}.)
// Whenever Prowl attacks, exile up to one other target tapped creature or Vehicle. For as long as that card remains exiled, its owner may play it.
// Whenever a player plays a card exiled with Prowl, you draw a card and convert Prowl.
// Prowl, Pursuit Vehicle: Living metal (During your turn, this Vehicle is also a creature.)
// Whenever another creature or Vehicle you control enters, put a +1/+1 counter on Prowl. If this is the second time this ability has resolved this turn, convert Prowl.
pub fn card() -> CardDefinition {
    let played = |kind| {
        Trigger::On(
            EventFilter::new(kind)
                .by(Who::Any)
                .with(EventPredicate::PlayedExiledWithSource),
        )
    };
    CardDefinition::creature(
        PROWL_STOIC_STRATEGIST_PROWL_PURSUIT_VEHICLE,
        "Prowl, Stoic Strategist",
        "{3}{W}",
        &["Robot"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{2}{W}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creature_or_vehicle().tapped(true).other()).optional()],
            Effect::seq(vec![
                // Rule 607.2a: linked to the ability below.
                Effect::ExileWithSource(Objects::Target(0)).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        player: Some(PlayerRef::OwnerOfTarget(0)),
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever Prowl attacks, exile up to one other target tapped creature or Vehicle. For as long as that card remains exiled, its owner may play it."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                played(EventKind::SpellCast),
                played(EventKind::LandPlayed),
            ]),
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::Convert(Objects::This)]),
        )
        .with_text("Whenever a player plays a card exiled with Prowl, you draw a card and convert Prowl."),
    )
    .with_back_face(
        CardDefinition::artifact(
            PROWL_STOIC_STRATEGIST_PROWL_PURSUIT_VEHICLE,
            "Prowl, Pursuit Vehicle",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 3)
        .with_color_indicator(&[Color::White])
        .with_ability(Ability::living_metal())
        .with_ability(
            Ability::triggered(
                Trigger::enters(creature_or_vehicle().you_control().other()),
                vec![],
                Effect::seq(vec![
                    plus_one_counter(Objects::This),
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::ThisAbilityResolutionsThisTurn,
                            n: 2,
                        },
                        Effect::Convert(Objects::This),
                    ),
                ]),
            )
            .with_text("Whenever another creature or Vehicle you control enters, put a +1/+1 counter on Prowl. If this is the second time this ability has resolved this turn, convert Prowl."),
        ),
    )
}
