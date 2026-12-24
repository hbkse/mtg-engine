use crate::helpers::*;
use crate::ids::CHRONOSAVANT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Chronosavant: {1}{W}: Return this card from your graveyard to the battlefield tapped. You skip your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHRONOSAVANT, "Chronosavant", "{5}{W}", &["Giant"], 5, 5)
        .with_ability(graveyard_ability(
            vec![mana("{1}{W}")],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
                Effect::SkipTurns {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
            ]),
            None,
            "{1}{W}: Return this card from your graveyard to the battlefield tapped. You skip your next turn.",
        ))
}
