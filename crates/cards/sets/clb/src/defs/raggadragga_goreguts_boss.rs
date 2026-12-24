use crate::helpers::*;
use crate::ids::RAGGADRAGGA_GOREGUTS_BOSS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Raggadragga, Goreguts Boss: Each creature you control with a mana ability gets +2/+2.
// Whenever a creature you control with a mana ability attacks, untap it.
// Whenever you cast a spell, if at least seven mana was spent to cast it, untap target creature. It gets +7/+7 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    let with_mana_ability = || creatures_you_control().with_mana_ability();
    CardDefinition::creature(RAGGADRAGGA_GOREGUTS_BOSS, "Raggadragga, Goreguts Boss", "{2}{R}{G}", &["Human", "Boar"], 4, 4)
        .legendary()
        .with_ability(Ability::anthem(with_mana_ability(), 2, 2))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(with_mana_ability()),
                vec![],
                Effect::Untap(Objects::Triggering),
            )
            .with_text("Whenever a creature you control with a mana ability attacks, untap it."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::you_cast(ObjectFilter::spell()),
                Condition::AmountAtLeast {
                    amount: mana_spent_on(Objects::Triggering),
                    n: 7,
                },
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::Untap(Objects::Target(0)),
                    pump_and_grant(Objects::Target(0), 7, 7, Keyword::Trample),
                ]),
            )
            .with_text("Whenever you cast a spell, if at least seven mana was spent to cast it, untap target creature. It gets +7/+7 and gains trample until end of turn."),
        )
}
