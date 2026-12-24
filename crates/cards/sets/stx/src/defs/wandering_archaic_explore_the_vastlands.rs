use crate::helpers::*;
use crate::ids::WANDERING_ARCHAIC_EXPLORE_THE_VASTLANDS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, ResolutionCost,
    RestDestination, That,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Wandering Archaic: Whenever an opponent casts an instant or sorcery spell, they may pay {2}. If they don't, you may copy that spell. You may choose new targets for the copy.
// // Explore the Vastlands: Each player looks at the top five cards of their library and may reveal a land card and/or an instant or sorcery card from among them. Each player puts the cards they revealed this way into their hand and the rest on the bottom of their library in a random order. Each player gains 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERING_ARCHAIC_EXPLORE_THE_VASTLANDS,
        "Wandering Archaic",
        "{5}",
        &["Avatar"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, instant_or_sorcery_spell()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOf(That::Triggering),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::Optional {
                    effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                })),
            },
        )
        .with_text("Whenever an opponent casts an instant or sorcery spell, they may pay {2}. If they don't, you may copy that spell. You may choose new targets for the copy."),
    )
    .with_modal_back_face(
        CardDefinition::sorcery(
            WANDERING_ARCHAIC_EXPLORE_THE_VASTLANDS,
            "Explore the Vastlands",
            "{3}",
        )
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::each_player_finds(
                    PlayerRef::EachPlayer,
                    Effect::ChooseCards {
                        chooser: PlayerRef::ThatPlayer,
                        from: CardSource::TopOfLibrary(5),
                        filter: ObjectFilter::card_in_library()
                            .with_type(CardType::Land)
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                        min: 0,
                        max: 2,
                        destination: CardDestination::Hand,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        // "A land card and/or an instant or sorcery card".
                        together: vec![Together::EachMatchesADifferent(vec![
                            ObjectFilter::card_in_library().with_type(CardType::Land),
                            ObjectFilter::card_in_library()
                                .any_type(&[CardType::Instant, CardType::Sorcery]),
                        ])],
                    },
                ),
                Effect::GainLife {
                    player: PlayerRef::EachPlayer,
                    amount: Amount::Fixed(3),
                },
            ]),
        ),
    )
}
