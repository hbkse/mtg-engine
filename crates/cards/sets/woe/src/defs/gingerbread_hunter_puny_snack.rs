use crate::helpers::*;
use crate::ids::GINGERBREAD_HUNTER_PUNY_SNACK;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Gingerbread Hunter: When this creature enters, create a Food token.
// // Puny Snack: Target creature gets -2/-2 until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GINGERBREAD_HUNTER_PUNY_SNACK,
        "Gingerbread Hunter",
        "{4}{G}",
        &["Giant"],
        5,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("woe", token_ids::FOOD), 1))
            .with_text("When this creature enters, create a Food token."),
    )
    .with_adventure(
        CardDefinition::instant(GINGERBREAD_HUNTER_PUNY_SNACK, "Puny Snack", "{2}{B}")
            .with_subtypes(&["Adventure"])
            .spell(vec![TargetSpec::creature()], Effect::pump(0, -2, -2)),
    )
}
