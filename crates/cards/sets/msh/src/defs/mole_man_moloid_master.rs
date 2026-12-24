use crate::helpers::*;
use crate::ids::MOLE_MAN_MOLOID_MASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mole Man, Moloid Master: You may play lands from your graveyard.
// Landfall — Whenever a land you control enters, create a 1/1 green Minion creature token named Moloid with "Whenever this token attacks, you may mill a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLE_MAN_MOLOID_MASTER,
        "Mole Man, Moloid Master",
        "{2}{G}",
        &["Human", "Villain"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_control()
            .with_type(CardType::Land),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::create_tokens(token("msh", token_ids::MOLOID), 1),
        )
        .with_text("Landfall — Whenever a land you control enters, create a 1/1 green Minion creature token named Moloid with \"Whenever this token attacks, you may mill a card.\""),
    )
}
