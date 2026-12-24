use crate::helpers::*;
use crate::ids::KARN_LIVING_LEGACY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, ResolutionCost, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Karn, Living Legacy: +1: Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// −1: Pay any amount of mana. Look at that many cards from the top of your library, then put one of those cards into your hand and the rest on the bottom of your library in a random order.
// −7: You get an emblem with "Tap an untapped artifact you control: This emblem deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(KARN_LIVING_LEGACY, "Karn, Living Legacy", "{4}", "Karn", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(1, vec![], create_powerstones(1))
                .with_text("+1: Create a tapped Powerstone token."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![],
                // Rules 107.1c / 107.3: "any amount" is an {X} the payer
                // chooses by the mana they pay (paying none is X = 0,
                // the same as declining); X is that amount.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{X}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibraryAmount(Amount::X),
                        filter: ObjectFilter::card_in_library(),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        together: vec![],
                    })),
                    otherwise: None,
                },
            )
            .with_text("−1: Pay any amount of mana. Look at that many cards from the top of your library, then put one of those cards into your hand and the rest on the bottom of your library in a random order."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::activated(
                        vec![Cost::tap_matching(ObjectFilter::permanent()
                                .with_type(CardType::Artifact)
                                .you_control()
                                .tapped(false), 1)],
                        vec![TargetSpec::any_target()],
                        Effect::damage(1, 0),
                    )
                    .with_text("Tap an untapped artifact you control: This emblem deals 1 damage to any target.")],
                },
            )
            .with_text("−7: You get an emblem with \"Tap an untapped artifact you control: This emblem deals 1 damage to any target.\""),
        )
}
