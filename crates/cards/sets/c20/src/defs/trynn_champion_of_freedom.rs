use crate::helpers::*;
use crate::ids::TRYNN_CHAMPION_OF_FREEDOM;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Trynn, Champion of Freedom: Partner with Silvar, Devourer of the Free (When this creature enters, target player may put Silvar into their hand from their library, then shuffle.)
// At the beginning of your end step, if you attacked this turn, create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRYNN_CHAMPION_OF_FREEDOM, "Trynn, Champion of Freedom", "{3}{W}", &["Human", "Soldier"], 3, 3)
        .legendary()
        .partner_with("Silvar, Devourer of the Free")
        .with_ability(
            // Rules 603.4 / 508.1: an attacker declared this turn.
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::you_attacked_this_turn(),
                vec![],
                Effect::create_tokens(token("iko", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
            )
            .with_text("At the beginning of your end step, if you attacked this turn, create a 1/1 white Human Soldier creature token."),
        )
}
