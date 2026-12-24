use crate::ids::MARDU_WARSHRIEKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Mardu Warshrieker: Raid — When this creature enters, if you attacked this turn, add {R}{W}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARDU_WARSHRIEKER,
        "Mardu Warshrieker",
        "{3}{R}",
        &["Orc", "Shaman"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::you_attacked_this_turn(),
            vec![],
            Effect::seq(vec![
                Effect::add_mana(ManaType::Red),
                Effect::add_mana(ManaType::White),
                Effect::add_mana(ManaType::Black),
            ]),
        )
        .with_text("Raid — When this creature enters, if you attacked this turn, add {R}{W}{B}."),
    )
}
