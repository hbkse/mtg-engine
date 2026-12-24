use crate::helpers::*;
use crate::ids::SPOILS_OF_EVIL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spoils of Evil: For each artifact or creature card in target opponent's graveyard, add {C} and you gain 1 life.
pub fn card() -> CardDefinition {
    let cards = || {
        ObjectFilter::card_in_graveyard()
            .any_type(&[CardType::Artifact, CardType::Creature])
            .controlled_by_target(0)
    };
    CardDefinition::instant(SPOILS_OF_EVIL, "Spoils of Evil", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Per {
                mana: ManaType::Colorless,
                filter: cards(),
            }),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(cards()),
            },
        ]),
    )
}
