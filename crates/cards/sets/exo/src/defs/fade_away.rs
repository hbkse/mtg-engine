use crate::helpers::*;
use crate::ids::FADE_AWAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Fade Away: For each creature, its controller sacrifices a permanent of their choice unless they pay {1}.
pub fn card() -> CardDefinition {
    let theirs = |count: Amount| Effect::ChooseObjects {
        chooser: PlayerRef::ThatPlayer,
        filter: ObjectFilter::permanent().controlled_by_that_player(),
        count,
        add_to_chosen: true,
        per_type: false,
        up_to: false,
        together: vec![],
    };
    let creatures = || Amount::named("their creatures");
    CardDefinition::sorcery(FADE_AWAY, "Fade Away", "{2}{U}")
        // Rules 101.4 / 608.2e: each player in turn counts their creatures, says for how
        // many they pay, pays, and chooses what to sacrifice for the others; then all of
        // it is sacrificed at once.
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::seq(vec![
                        Effect::call(
                            "their creatures",
                            Objects::Matching(ObjectFilter::creature().controlled_by_that_player()),
                        ),
                        Effect::ChosenBy {
                            chooser: PlayerRef::ThatPlayer,
                            effect: Box::new(Effect::ChooseNumber {
                                min: 0,
                                max: Some(creatures()),
                            }),
                        },
                        Effect::PayOrElse {
                            payer: PlayerRef::ThatPlayer,
                            cost: ResolutionCost::ManaAmount {
                                amount: Amount::ChosenNumber,
                            },
                            then: Some(Box::new(theirs(Amount::Minus(
                                Box::new(creatures()),
                                Box::new(Amount::ChosenNumber),
                            )))),
                            otherwise: Some(Box::new(theirs(creatures()))),
                        },
                    ])),
                }
                .named("chosen"),
                Effect::sacrifice_by(Objects::named("chosen"), PlayerRef::EachPlayer),
            ]),
        )
}
