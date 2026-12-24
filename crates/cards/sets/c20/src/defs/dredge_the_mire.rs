use crate::ids::DREDGE_THE_MIRE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dredge the Mire: Each opponent chooses a creature card in their graveyard. Put those cards onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DREDGE_THE_MIRE, "Dredge the Mire", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 101.4 / 608.2d: each chooses as this resolves.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(
                    Effect::ChooseCards {
                        chooser: PlayerRef::ThatPlayer,
                        from: CardSource::GraveyardOf(PlayerRef::ThatPlayer),
                        filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Stay,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }
                    .joining("chosen"),
                ),
            },
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                under: Some(PlayerRef::Controller),
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}
