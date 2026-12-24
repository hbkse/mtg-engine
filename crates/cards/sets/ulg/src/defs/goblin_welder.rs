use crate::ids::GOBLIN_WELDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Goblin Welder: {T}: Choose target artifact a player controls and target artifact card in that player's graveyard. If both targets are still legal as this ability resolves, that player simultaneously sacrifices the artifact and returns the artifact card to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_WELDER, "Goblin Welder", "{R}", &["Goblin", "Artificer"], 1, 1)
// The other target is an artifact card in that player's graveyard; nothing happens unless both are still legal.
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact)), TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Artifact).owned_by(ControllerFilter::TargetPlayerOrController(0)))], Effect::when(Condition::All(vec![Condition::Matches { what: Objects::Target(0), filter: ObjectFilter::permanent().with_type(CardType::Artifact) }, Condition::Matches { what: Objects::Target(1), filter: ObjectFilter::card_in_graveyard().with_type(CardType::Artifact) }]), Effect::AsOthersEnter { enter: Box::new(Effect::PutOntoBattlefield { what: Objects::Target(1), owner_controls: true, under: None, attached_to: None, tapped: false, counters: vec![] }), with: Box::new(Effect::sacrifice_by(Objects::Target(0), PlayerRef::ControllerOfTarget(0))) })).with_text("{T}: Choose target artifact a player controls and target artifact card in that player's graveyard. If both targets are still legal as this ability resolves, that player simultaneously sacrifices the artifact and returns the artifact card to the battlefield."))
}
