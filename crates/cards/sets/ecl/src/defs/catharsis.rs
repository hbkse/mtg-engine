use crate::helpers::*;
use crate::ids::CATHARSIS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;

// Catharsis: When this creature enters, if {W}{W} was spent to cast it, create two 1/1 green and white Kithkin creature tokens.
// When this creature enters, if {R}{R} was spent to cast it, creatures you control get +1/+1 and gain haste until end of turn.
// Evoke {R/W}{R/W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CATHARSIS,
        "Catharsis",
        "{4}{R/W}{R/W}",
        &["Elemental", "Incarnation"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            spent_two(ManaType::White),
            vec![],
            Effect::create_tokens(token("ecl", token_ids::KITHKIN), 2),
        )
        .with_text("When this creature enters, if {W}{W} was spent to cast it, create two 1/1 green and white Kithkin creature tokens."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            spent_two(ManaType::Red),
            vec![],
            Effect::seq(vec![
                pump_team(1, 1),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Haste),
            ]),
        )
        .with_text("When this creature enters, if {R}{R} was spent to cast it, creatures you control get +1/+1 and gain haste until end of turn."),
    )
    .evoke("{R/W}{R/W}")
}
