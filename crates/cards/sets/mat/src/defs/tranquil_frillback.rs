use crate::helpers::*;
use crate::ids::TRANQUIL_FRILLBACK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tranquil Frillback: When this creature enters, you may pay {G} up to three times. When you pay this cost one or more times, choose up to that many —
// • Destroy target artifact or enchantment.
// • Exile target player's graveyard.
// • You gain 4 life.
pub fn card() -> CardDefinition {
    // Rules 603.12 / 603.12a: paying {G} one, two or three times (the same
    // as paying {G}, {G}{G} or {G}{G}{G} once) triggers the reflexive
    // ability once, with up to that many modes (700.2d).
    let modes = |times: i32| {
        Effect::reflexive_modal(
            vec![
                (
                    vec![TargetSpec::object(artifact_or_enchantment())],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .owned_by(mtg_engine_core::target::ControllerFilter::TargetPlayer(0)),
                    )),
                ),
                (vec![], Effect::gain_life(4)),
            ],
            Amount::Fixed(times),
            true,
        )
    };
    let pay = |times: usize| Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::Mana {
            mana: cost(&"{G}".repeat(times)),
            life: 0,
        },
        then: Some(Box::new(modes(times as i32))),
        otherwise: None,
    };
    CardDefinition::creature(
        TRANQUIL_FRILLBACK,
        "Tranquil Frillback",
        "{2}{G}",
        &["Dinosaur"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::ChoiceOf(vec![
            Effect::seq(vec![]),
            pay(1),
            pay(2),
            pay(3),
        ]))
        .with_text("When this creature enters, you may pay {G} up to three times. When you pay this cost one or more times, choose up to that many —\n• Destroy target artifact or enchantment.\n• Exile target player's graveyard.\n• You gain 4 life."),
    )
}
