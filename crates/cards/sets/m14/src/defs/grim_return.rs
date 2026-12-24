use crate::ids::GRIM_RETURN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grim Return: Choose target creature card in a graveyard that was put there from the battlefield this turn. Put that card onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRIM_RETURN, "Grim Return", "{2}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .put_into_graveyard_from_battlefield_this_turn(),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}
