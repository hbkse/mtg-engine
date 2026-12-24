use crate::helpers::*;
use crate::ids::STAMPEDING_ELK_HERD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Stampeding Elk Herd: Formidable — Whenever this creature attacks, if creatures you control have total power 8 or greater, creatures you control gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STAMPEDING_ELK_HERD, "Stampeding Elk Herd", "{3}{G}{G}", &["Elk"], 5, 5)
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::AmountAtLeast {
        amount: Amount::Aggregate { over: Objects::Matching(creatures_you_control()), what: Aggregate::TotalPower },
        n: 8,
    },
            vec![],
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
        )
        .with_text("Formidable — Whenever this creature attacks, if creatures you control have total power 8 or greater, creatures you control gain trample until end of turn."),
    )
}
