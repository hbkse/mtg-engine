use crate::helpers::*;
use crate::ids::SQUAD_COMMANDER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Squad Commander: When this creature enters, create a 1/1 white Kor Warrior creature token for each creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
// At the beginning of combat on your turn, if you have a full party, creatures you control get +1/+0 and gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    let team = || Objects::Matching(creatures_you_control());
    CardDefinition::creature(SQUAD_COMMANDER, "Squad Commander", "{3}{W}", &["Kor", "Warrior"], 3, 3)
        .with_ability(
            Ability::when_enters(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("znr", token_ids::KOR_WARRIOR),
                party_size(),
            ))
            .with_text("When this creature enters, create a 1/1 white Kor Warrior creature token for each creature in your party."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                full_party(),
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: team(),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(0),
                    },
                    Effect::gain_keyword(team(), Keyword::Indestructible),
                ]),
            )
            .with_text("At the beginning of combat on your turn, if you have a full party, creatures you control get +1/+0 and gain indestructible until end of turn."),
        )
}
