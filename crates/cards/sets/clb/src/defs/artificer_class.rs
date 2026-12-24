use crate::helpers::*;
use crate::ids::ARTIFICER_CLASS;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Artificer Class: (Gain the next level as a sorcery to add its ability.)
// The first artifact spell you cast each turn costs {1} less to cast.
// {1}{U}: Level 2
// When this Class becomes level 2, reveal cards from the top of your library until you reveal an artifact card. Put that card into your hand and the rest on the bottom of your library in a random order.
// {5}{U}: Level 3
// At the beginning of your end step, create a token that's a copy of target artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::class(ARTIFICER_CLASS, "Artificer Class", "{1}{U}")
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().nth_among_spells_this_turn(
                1,
                ObjectFilter::spell().with_type(CardType::Artifact),
            ),
            amount: 1,
            per: None,
        }))
        .class_level(
            2,
            "{1}{U}",
            vec![
                Ability::triggered(
                    Trigger::this_class_becomes_level(2),
                    vec![],
                    Effect::RevealUntil {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                        destination: CardDestination::Hand,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        count: None,
                        choose: None,
                    },
                )
                .with_text("When this Class becomes level 2, reveal cards from the top of your library until you reveal an artifact card. Put that card into your hand and the rest on the bottom of your library in a random order."),
            ],
        )
        .class_level(
            3,
            "{5}{U}",
            vec![
                Ability::triggered(
                    Trigger::your_end_step(),
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    )],
                    token_copy(Objects::Target(0), CopyExceptions::default()),
                )
                .with_text("At the beginning of your end step, create a token that's a copy of target artifact you control."),
            ],
        )
}
