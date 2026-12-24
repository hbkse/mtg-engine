use crate::helpers::*;
use crate::ids::NOT_DEAD_AFTER_ALL;
use crate::token_ids::WICKED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Not Dead After All: Until end of turn, target creature you control gains "When this creature dies, return it to the battlefield tapped under its owner's control, then create a Wicked Role token attached to it." (Enchanted creature gets +1/+1. When this token is put into a graveyard, each opponent loses 1 life.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(NOT_DEAD_AFTER_ALL, "Not Dead After All", "{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().you_control())],
        Effect::gain_ability(
            Objects::Target(0),
            Ability::when_dies(Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }.named("entered"),
                create_role(WICKED, Objects::named("entered")),
            ]))
            .with_text("When this creature dies, return it to the battlefield tapped under its owner's control, then create a Wicked Role token attached to it."),
        ),
    )
}
