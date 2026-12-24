use crate::helpers::*;
use crate::ids::SUNBLADE_ELF;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Sunblade Elf: This creature gets +1/+1 as long as you control a Plains.
// {4}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNBLADE_ELF,
        "Sunblade Elf",
        "{G}",
        &["Elf", "Warrior"],
        1,
        1,
    )
    .with_ability(self_static(
        you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .subtype("Plains"),
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(
        Ability::activated(vec![mana("{4}{W}")], vec![], pump_team(1, 1))
            .with_text("{4}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
