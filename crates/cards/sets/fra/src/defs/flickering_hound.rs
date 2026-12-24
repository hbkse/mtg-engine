use crate::ids::FLICKERING_HOUND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flickering Hound: Whenever you cast a creature spell, exile up to one other target creature you control, then return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLICKERING_HOUND, "Flickering Hound", "{3}{W}", &["Dog"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(Creature)),
                vec![TargetSpec::creature().you_control().other().optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // "That card": the object it became in exile (400.7j).
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ]),
            )
            .with_text("Whenever you cast a creature spell, exile up to one other target creature you control, then return that card to the battlefield under its owner's control."),
        )
}
