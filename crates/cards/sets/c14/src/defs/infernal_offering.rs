use crate::ids::INFERNAL_OFFERING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Infernal Offering: Choose an opponent. You and that player each sacrifice a creature. Each player who sacrificed a creature this way draws two cards.
// Choose an opponent. Return a creature card from your graveyard to the battlefield, then that player returns a creature card from their graveyard to the battlefield.
pub fn card() -> CardDefinition {
    // Two players: each "choose an opponent" has one to choose.
    let return_one = |chooser| Effect::ChooseCards {
        chooser,
        from: CardSource::Graveyard,
        filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        min: 1,
        max: 1,
        destination: CardDestination::Battlefield,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::sorcery(INFERNAL_OFFERING, "Infernal Offering", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::Sacrificed)
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisResolution,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(2),
                    },
                )),
            },
            return_one(PlayerRef::Controller),
            return_one(PlayerRef::EachOpponent),
        ]),
    )
}
