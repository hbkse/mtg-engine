use crate::helpers::*;
use crate::ids::MICA_READER_OF_RUINS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Mica, Reader of Ruins: Ward—Pay 3 life. (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays 3 life.)
// Whenever you cast an instant or sorcery spell, you may sacrifice an artifact. If you do, copy that spell and you may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MICA_READER_OF_RUINS,
        "Mica, Reader of Ruins",
        "{3}{R}",
        &["Human", "Artificer"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::ward("", 3))
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().with_type(Artifact).you_control(),
                },
                then: Some(Box::new(Effect::copy_spell(Objects::Triggering))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell, you may sacrifice an artifact. If you do, copy that spell and you may choose new targets for the copy."),
    )
}
