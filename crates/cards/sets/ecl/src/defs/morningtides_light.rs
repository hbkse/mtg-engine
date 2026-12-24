use crate::helpers::*;
use crate::ids::MORNINGTIDES_LIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Morningtide's Light: Exile any number of target creatures. At the beginning of the next end step, return those cards to the battlefield tapped under their owners' control.
// Until your next turn, prevent all damage that would be dealt to you.
// Exile Morningtide's Light.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MORNINGTIDES_LIGHT, "Morningtide's Light", "{3}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature()).any_number()],
        Effect::seq(vec![
            // "Those cards" are the ones this spell exiled (rule 607.2a),
            // still in exile when the delayed trigger resolves.
            Effect::ExileWithSource(Objects::EachTarget),
            at_next_end_step(Effect::PutOntoBattlefield {
                what: Objects::ExiledWithThis,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            }),
            Effect::UntilYourNextTurn(Box::new(Effect::prevent_damage_to_players(
                PlayerRef::Controller,
            ))),
            Effect::exile(Objects::This),
        ]),
    )
}
