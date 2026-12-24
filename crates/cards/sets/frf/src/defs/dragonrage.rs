use crate::helpers::*;
use crate::ids::DRAGONRAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Dragonrage: Add {R} for each attacking creature you control. Until end of turn, attacking creatures you control gain "{R}: This creature gets +1/+0 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRAGONRAGE, "Dragonrage", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Per {
                mana: ManaType::Red,
                filter: creatures_you_control().attacking(),
            }),
            Effect::gain_ability(
                Objects::Matching(creatures_you_control().attacking()),
                Ability::activated(
                    vec![mana("{R}")],
                    vec![],
                    Effect::Pump {
                        what: Objects::This,
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(0),
                    },
                )
                .with_text("{R}: This creature gets +1/+0 until end of turn."),
            ),
        ]),
    )
}
