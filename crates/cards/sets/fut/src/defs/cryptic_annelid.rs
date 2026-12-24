use crate::ids::CRYPTIC_ANNELID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cryptic Annelid: When this creature enters, scry 1, then scry 2, then scry 3. (To scry X, look at the top X cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYPTIC_ANNELID,
        "Cryptic Annelid",
        "{3}{U}",
        &["Worm", "Beast"],
        1,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::scry(1),
            Effect::scry(2),
            Effect::scry(3),
        ]))
        .with_text("When this creature enters, scry 1, then scry 2, then scry 3."),
    )
}
