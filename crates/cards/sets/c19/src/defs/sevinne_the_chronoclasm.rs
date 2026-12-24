use crate::helpers::instant_or_sorcery_spell;
use crate::ids::SEVINNE_THE_CHRONOCLASM;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Sevinne, the Chronoclasm: Prevent all damage that would be dealt to Sevinne.
// Whenever you cast your first instant or sorcery spell from your graveyard each turn, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEVINNE_THE_CHRONOCLASM,
        "Sevinne, the Chronoclasm",
        "{2}{U}{R}{W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        from: None,
        to_player: None,
        amount: Default::default(),
    }))
    .with_ability(
        // Rule 601.2i.
        Ability::triggered(
            Trigger::casts_nth(
                Who::You,
                instant_or_sorcery_spell()
                    .cast_from(FilterZone::Graveyard)
                    .owned_by(ControllerFilter::You),
                1,
            ),
            vec![],
            Effect::copy_spell(Objects::Triggering),
        )
        .with_text("Whenever you cast your first instant or sorcery spell from your graveyard each turn, copy that spell. You may choose new targets for the copy."),
    )
}
