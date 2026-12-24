use crate::helpers::*;
use crate::ids::DROWNER_OF_TRUTH_DROWNED_JUNGLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::{Blue, Colorless, Green};

// Drowner of Truth: Devoid (This card has no color.)
// When you cast this spell, if {C} was spent to cast it, create two 0/1 colorless Eldrazi Spawn creature tokens with "Sacrifice this token: Add {C}."
// // Drowned Jungle: This land enters tapped.
// {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROWNER_OF_TRUTH_DROWNED_JUNGLE,
        "Drowner of Truth",
        "{5}{G/U}{G/U}",
        &["Eldrazi"],
        7,
        6,
    )
    .devoid()
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast_this_spell(),
            spent(Colorless),
            vec![],
            Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 2),
        )
        .with_text("When you cast this spell, if {C} was spent to cast it, create two 0/1 colorless Eldrazi Spawn creature tokens with \"Sacrifice this token: Add {C}.\""),
    )
    .with_modal_back_face(
        CardDefinition::land(DROWNER_OF_TRUTH_DROWNED_JUNGLE, "Drowned Jungle")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana_of_choice(&[Green, Blue])),
    )
}
