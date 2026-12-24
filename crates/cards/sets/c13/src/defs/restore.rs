use crate::ids::RESTORE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Restore: Put target land card from a graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RESTORE, "Restore", "{1}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(CardType::Land),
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
