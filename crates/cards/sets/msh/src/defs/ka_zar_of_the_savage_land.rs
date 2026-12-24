use crate::helpers::*;
use crate::ids::KA_ZAR_OF_THE_SAVAGE_LAND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ka-Zar of the Savage Land: You may look at the top card of your library any time.
// You may play lands from the top of your library.
// When Ka-Zar enters, create Zabu, a legendary 2/2 green Cat creature token with "Landfall — Whenever a land you control enters, put a +1/+1 counter on Zabu."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KA_ZAR_OF_THE_SAVAGE_LAND,
        "Ka-Zar of the Savage Land",
        "{4}{G}",
        &["Human", "Barbarian", "Hero"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .with_type(CardType::Land)
            .top_of_library(),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("msh", token_ids::ZABU), 1))
            .with_text("When Ka-Zar enters, create Zabu, a legendary 2/2 green Cat creature token with \"Landfall — Whenever a land you control enters, put a +1/+1 counter on Zabu.\""),
    )
}
