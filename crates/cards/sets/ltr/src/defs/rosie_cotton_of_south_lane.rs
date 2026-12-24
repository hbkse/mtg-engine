use crate::helpers::*;
use crate::ids::ROSIE_COTTON_OF_SOUTH_LANE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rosie Cotton of South Lane: When Rosie Cotton enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Whenever you create a token, put a +1/+1 counter on target creature you control other than Rosie Cotton.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROSIE_COTTON_OF_SOUTH_LANE, "Rosie Cotton of South Lane", "{2}{W}", &["Halfling", "Peasant"], 1, 1)
    .legendary()
    .with_ability(Ability::when_enters(Effect::create_tokens(token("ltr", token_ids::FOOD), 1)).with_text("When Rosie Cotton enters, create a Food token."))
    .with_ability(
        Ability::triggered(
            // Rule 111.2: who creates a token is its owner.
            Trigger::enters(ObjectFilter::permanent().token(true).you_own()),
            vec![TargetSpec::object(creatures_you_control().other())],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Whenever you create a token, put a +1/+1 counter on target creature you control other than Rosie Cotton."),
    )
}
