use crate::helpers::*;
use crate::ids::MELEK_IZZET_PARAGON;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Melek, Izzet Paragon: Play with the top card of your library revealed.
// You may cast instant and sorcery spells from the top of your library.
// Whenever you cast an instant or sorcery spell from your library, copy it. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MELEK_IZZET_PARAGON, "Melek, Izzet Paragon", "{4}{U}{R}", &["Weird", "Wizard"], 2, 4).legendary().with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed))
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_library()
                .you_control()
                .any_type(&[CardType::Instant, CardType::Sorcery])
                .top_of_library(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    instant_or_sorcery_spell().cast_from(FilterZone::Library),
                ),
                vec![],
                Effect::copy_spell(Objects::Triggering),
            )
            .with_text("Whenever you cast an instant or sorcery spell from your library, copy it. You may choose new targets for the copy."),
        )
}
