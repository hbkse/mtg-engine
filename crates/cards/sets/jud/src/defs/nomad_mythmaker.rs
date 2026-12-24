use crate::helpers::*;
use crate::ids::NOMAD_MYTHMAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nomad Mythmaker: {W}, {T}: Put target Aura card from a graveyard onto the battlefield under your control attached to a creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOMAD_MYTHMAKER,
        "Nomad Mythmaker",
        "{2}{W}",
        &["Human", "Nomad", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().subtype("Aura"),
            )],
            Effect::seq(vec![
                // Rules 303.4f / 303.4i: the creature is chosen as it
                // resolves, one the Aura can enchant under your control;
                // with none, the Aura stays in the graveyard.
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::creature().you_control().attachable_by(0),
                    1,
                ).named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: Some(PlayerRef::Controller),
                    attached_to: Some(Objects::named("chosen")),
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("{W}, {T}: Put target Aura card from a graveyard onto the battlefield under your control attached to a creature you control."),
    )
}
