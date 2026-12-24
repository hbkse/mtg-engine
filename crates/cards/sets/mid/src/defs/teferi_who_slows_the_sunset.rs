use crate::ids::TEFERI_WHO_SLOWS_THE_SUNSET;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Teferi, Who Slows the Sunset: +1: Choose up to one target artifact, up to one target creature, and up to one target land. Untap the chosen permanents you control. Tap the chosen permanents you don't control. You gain 2 life.
// −2: Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.
// −7: You get an emblem with "Untap all permanents you control during each opponent's untap step" and "You draw a card during each opponent's draw step."
pub fn card() -> CardDefinition {
    let target =
        |t: CardType| TargetSpec::object(ObjectFilter::permanent().with_type(t)).optional();
    let chosen = || ObjectFilter::permanent().among_targets();
    CardDefinition::planeswalker(
        TEFERI_WHO_SLOWS_THE_SUNSET,
        "Teferi, Who Slows the Sunset",
        "{2}{W}{U}",
        "Teferi",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![
                target(CardType::Artifact),
                target(CardType::Creature),
                target(CardType::Land),
            ],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(chosen().you_control())),
                Effect::Tap(Objects::Matching(chosen().opponent_controls())),
                Effect::gain_life(2),
            ]),
        )
        .with_text("+1: Choose up to one target artifact, up to one target creature, and up to one target land. Untap the chosen permanents you control. Tap the chosen permanents you don't control. You gain 2 life."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .with_text("−2: Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order."),
    )
    // Rules 114.1 / 504.1: the emblem's draw is part of the opponent's draw
    // step's draw (not a trigger).
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![
                    Ability::Static(StaticAbility::UntapDuringOtherPlayersUntapSteps {
                        filter: ObjectFilter::permanent().you_control(),
                    }),
                    Ability::Static(StaticAbility::DrawsDuringOpponentsDrawSteps),
                ],
            },
        )
        .with_text("−7: You get an emblem with \"Untap all permanents you control during each opponent's untap step\" and \"You draw a card during each opponent's draw step.\""),
    )
}
