use crate::ids::NIGHTSHADE_ASSASSIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Nightshade Assassin: First strike
// When this creature enters, you may reveal X black cards in your hand. If you do, target creature gets -X/-X until end of turn.
// Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    let x = || {
        Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::named("revealed"),
                what: Aggregate::Count,
            }),
            -1,
        )
    };
    CardDefinition::creature(
        NIGHTSHADE_ASSASSIN,
        "Nightshade Assassin",
        "{2}{B}{B}",
        &["Human", "Assassin"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            // X is chosen as the ability resolves (and a target that became
            // illegal means no reveal at all).
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().color(Color::Black),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                // Rule 701.20a.
                Effect::Reveal(Objects::named("taken")).named("revealed"),
                Effect::Pump {
                    what: Objects::Target(0),
                    power: x(),
                    toughness: x(),
                },
            ]),
        )
        .with_text("When this creature enters, you may reveal X black cards in your hand. If you do, target creature gets -X/-X until end of turn."),
    )
    .with_ability(Ability::madness("{1}{B}"))
}
