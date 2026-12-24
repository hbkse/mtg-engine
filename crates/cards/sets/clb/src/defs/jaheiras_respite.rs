use crate::helpers::*;
use crate::ids::JAHEIRAS_RESPITE;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Jaheira's Respite: Search your library for up to X basic land cards, where X is the number of creatures attacking you, put those cards onto the battlefield tapped, then shuffle.
// Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JAHEIRAS_RESPITE, "Jaheira's Respite", "{4}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Search {
                filter: ObjectFilter::basic_land_card_in_library(),
                max: count(ObjectFilter::creature().attacking_player(ControllerFilter::You)),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
                shuffle: true,
            },
            // Rules 615.1a, 611.2c: a prevention effect for the rest of the
            // turn, covering creatures that arrive later too.
            Effect::this_turn_only(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            }),
        ]),
    )
}
