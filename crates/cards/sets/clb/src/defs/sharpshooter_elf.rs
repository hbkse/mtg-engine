use crate::helpers::*;
use crate::ids::SHARPSHOOTER_ELF;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Sharpshooter Elf: Reach
// Sharpshooter Elf's power is equal to the number of creatures you control.
// When this creature enters, it deals damage equal to its power to target creature with flying an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHARPSHOOTER_ELF, "Sharpshooter Elf", "{2}{G}", &["Elf", "Ranger"], 0, 2)
        .star_pt(true, false)
        .with_keywords(&[Keyword::Reach])
        .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: Amount::Fixed(2),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    opponents_creature().with_keyword(Keyword::Flying),
                )],
                // Rule 608.2h: its power as it last existed, if it's gone.
                deals_its(Objects::This, 0, Quantity::Power),
            )
            .with_text("When this creature enters, it deals damage equal to its power to target creature with flying an opponent controls."),
        )
}
