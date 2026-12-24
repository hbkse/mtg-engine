use crate::ids::POLYMORPH;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Polymorph: Destroy target creature. It can't be regenerated. Its controller reveals cards from the top of their library until they reveal a creature card. The player puts that card onto the battlefield, then shuffles all other cards revealed this way into their library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(POLYMORPH, "Polymorph", "{3}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 701.19c.
            Effect::destroy_no_regeneration(Objects::Target(0)),
            // Rule 701.20a; "its controller" as it last existed (608.2h),
            // who puts the card onto the battlefield under their control.
            Effect::RevealUntil {
                player: PlayerRef::ControllerOfTarget(0),
                filter: ObjectFilter::card_in_library().with_type(Creature),
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                count: None,
                choose: None,
            },
        ]),
    )
}
