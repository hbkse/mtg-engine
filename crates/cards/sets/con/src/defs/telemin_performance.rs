use crate::ids::TELEMIN_PERFORMANCE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Telemin Performance: Target opponent reveals cards from the top of their library until they reveal a creature card. That player puts all noncreature cards revealed this way into their graveyard, then you put the creature card onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TELEMIN_PERFORMANCE, "Telemin Performance", "{3}{U}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::RevealUntil {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Library).with_type(CardType::Creature),
                destination: CardDestination::Stay,
                rest: RestDestination::Graveyard,
                count: None,
                choose: None,
            }
            .named("revealed"),
            Effect::PutOntoBattlefield {
                what: Objects::named("revealed"),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: Some(PlayerRef::Controller),
                attached_to: None,
            },
        ]),
    )
}
