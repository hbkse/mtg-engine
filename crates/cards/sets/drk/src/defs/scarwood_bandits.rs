use crate::helpers::*;
use crate::ids::SCARWOOD_BANDITS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scarwood Bandits: Forestwalk
// {2}{G}, {T}: Unless an opponent pays {2}, gain control of target artifact for as long as this creature remains on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCARWOOD_BANDITS,
        "Scarwood Bandits",
        "{2}{G}{G}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Forestwalk])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::PayOrElse {
                payer: PlayerRef::EachOpponent,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::ForAsLongAs {
                    condition: ForAsLongAs::SourceRemainsOnBattlefield,
                    effect: Box::new(Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    }),
                })),
            },
        )
        .with_text("{2}{G}, {T}: Unless an opponent pays {2}, gain control of target artifact for as long as this creature remains on the battlefield."),
    )
}
