use crate::ids::CAPITAL_PUNISHMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Capital Punishment: Council's dilemma — Starting with you, each player votes for death or taxes. Each opponent sacrifices a creature of their choice for each death vote and discards a card for each taxes vote.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CAPITAL_PUNISHMENT, "Capital Punishment", "{4}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::vote(&["death", "taxes"]),
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature(),
                count: Amount::votes(0),
            },
            Effect::Discard {
                player: PlayerRef::EachOpponent,
                count: Some(Amount::votes(1)),
            },
        ]),
    )
}
