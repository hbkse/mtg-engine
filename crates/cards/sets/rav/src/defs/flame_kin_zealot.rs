use crate::helpers::*;
use crate::ids::FLAME_KIN_ZEALOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Flame-Kin Zealot: When this creature enters, creatures you control get +1/+1 and gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLAME_KIN_ZEALOT, "Flame-Kin Zealot", "{1}{R}{R}{W}", &["Elemental", "Berserker"], 2, 2)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Haste),
            ]))
            .with_text("When this creature enters, creatures you control get +1/+1 and gain haste until end of turn."),
        )
}
