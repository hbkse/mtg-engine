use crate::helpers::*;
use crate::ids::PATH_TO_EXILE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Path to Exile: Exile target creature. Its controller may search their library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PATH_TO_EXILE, "Path to Exile", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOfTarget(0),
                effect: Box::new(Effect::Optional {
                    effect: Box::new(search_basic_lands(1, CardDestination::BattlefieldTapped)),
                }),
            },
        ]),
    )
}
