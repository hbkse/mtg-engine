use crate::ids::DREAMS_OF_STEEL_AND_OIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dreams of Steel and Oil: Target opponent reveals their hand. You choose an artifact or creature card from it, then choose an artifact or creature card from their graveyard. Exile the chosen cards.
pub fn card() -> CardDefinition {
    let choose = |from: CardSource, filter: ObjectFilter| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from,
        filter,
        min: 1,
        max: 1,
        destination: CardDestination::Exile,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::sorcery(DREAMS_OF_STEEL_AND_OIL, "Dreams of Steel and Oil", "{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            choose(
                CardSource::HandOf(PlayerRef::Target(0)),
                ObjectFilter::card_in_hand().any_type(&[
                    mtg_engine_core::card::CardType::Artifact,
                    mtg_engine_core::card::CardType::Creature,
                ]),
            ),
            choose(
                CardSource::GraveyardOf(PlayerRef::Target(0)),
                ObjectFilter::card_in_graveyard().any_type(&[
                    mtg_engine_core::card::CardType::Artifact,
                    mtg_engine_core::card::CardType::Creature,
                ]),
            ),
        ]),
    )
}
