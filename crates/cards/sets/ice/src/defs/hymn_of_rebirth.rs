use crate::ids::HYMN_OF_REBIRTH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hymn of Rebirth: Put target creature card from a graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HYMN_OF_REBIRTH, "Hymn of Rebirth", "{3}{G}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: Some(PlayerRef::Controller),
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}
