use crate::helpers::*;
use crate::ids::EMPEROR_MIHAIL_II;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Emperor Mihail II: You may look at the top card of your library any time.
// You may cast Merfolk spells from the top of your library.
// Whenever you cast a Merfolk spell, you may pay {1}. If you do, create a 1/1 blue Merfolk creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMPEROR_MIHAIL_II,
        "Emperor Mihail II",
        "{1}{U}{U}",
        &["Merfolk", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .subtype("Merfolk")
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
            Trigger::you_cast(ObjectFilter::spell().subtype("Merfolk")),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("dmu", token_ids::MERFOLK_1_1_BLUE),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a Merfolk spell, you may pay {1}. If you do, create a 1/1 blue Merfolk creature token."),
    )
}
