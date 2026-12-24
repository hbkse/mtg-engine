use crate::ids::TAWNOS_THE_TOYMAKER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tawnos, the Toymaker: Whenever you cast a Beast or Bird creature spell, you may copy it, except the copy is an artifact in addition to its other types. (The copy becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAWNOS_THE_TOYMAKER,
        "Tawnos, the Toymaker",
        "{3}{G}{U}",
        &["Human", "Artificer"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .subtype("Beast")
                    .subtype("Bird"),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::copy_spell_same_targets(Objects::Triggering).copy_except(CopyExceptions {
                        add_types: vec![CardType::Artifact],
                        ..Default::default()
                    })),
            },
        )
        .with_text("Whenever you cast a Beast or Bird creature spell, you may copy it, except the copy is an artifact in addition to its other types. (The copy becomes a token.)"),
    )
}
