use crate::ids::FALL_OF_THE_THRAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Fall of the Thran: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Destroy all lands.
// II, III — Each player returns two land cards from their graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::saga(FALL_OF_THE_THRAN, "Fall of the Thran", "{5}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )),
            )
            .with_text("I — Destroy all lands."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![],
                Effect::each_player_finds(
                    PlayerRef::EachPlayer,
                    Effect::ChooseCards {
                        chooser: PlayerRef::ThatPlayer,
                        from: CardSource::Graveyard,
                        filter: ObjectFilter::card_in_graveyard().with_type(CardType::Land),
                        min: 2,
                        max: 2,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ),
            )
            .with_text("II, III — Each player returns two land cards from their graveyard to the battlefield."),
        )
}
