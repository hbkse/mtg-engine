use crate::helpers::*;
use crate::ids::CRYPT_OF_THE_ETERNALS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Crypt of the Eternals: When this land enters, you gain 1 life.
// {T}: Add {C}.
// {1}, {T}: Add {U}, {B}, or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(CRYPT_OF_THE_ETERNALS, "Crypt of the Eternals")
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(1))
                .with_text("When this land enters, you gain 1 life."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: vec![ManaType::Blue, ManaType::Black, ManaType::Red],
                count: 1,
            }),
        ))
}
