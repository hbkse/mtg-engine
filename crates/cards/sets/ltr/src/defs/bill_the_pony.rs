use crate::helpers::*;
use crate::ids::BILL_THE_PONY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bill the Pony: When Bill the Pony enters, create two Food tokens. (They're artifacts with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Sacrifice a Food: Until end of turn, target creature you control assigns combat damage equal to its toughness rather than its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BILL_THE_PONY, "Bill the Pony", "{3}{W}", &["Horse"], 1, 4)
    .legendary()
    .with_ability(Ability::when_enters(Effect::create_tokens(token("ltr", token_ids::FOOD), 2)).with_text("When Bill the Pony enters, create two Food tokens."))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food"))],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::rule_about(Objects::Target(0), |filter| {
                StaticAbility::AssignCombatDamageByToughness { filter }
            }),
        )
        .with_text("Sacrifice a Food: Until end of turn, target creature you control assigns combat damage equal to its toughness rather than its power."),
    )
}
