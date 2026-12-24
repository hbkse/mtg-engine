use crate::helpers::*;
use crate::ids::CYCLE_OF_RENEWAL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cycle of Renewal: Sacrifice a land. Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CYCLE_OF_RENEWAL, "Cycle of Renewal", "{2}{G}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    count: Amount::Fixed(1),
                },
                search_basic_lands(2, CardDestination::BattlefieldTapped),
            ]),
        )
}
