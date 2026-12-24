use crate::helpers::*;
use crate::ids::PROWESS_OF_THE_FAIR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Prowess of the Fair: Whenever another nontoken Elf is put into your graveyard from the battlefield, you may create a 1/1 green Elf Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PROWESS_OF_THE_FAIR, "Prowess of the Fair", "{1}{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Elf"])
        .with_ability(
            Ability::triggered(
                // Rule 603.10a: looks back at the Elf as it last existed.
                Trigger::put_into_graveyard_from(
                    ObjectFilter::permanent()
                        .subtype("Elf")
                        .token(false)
                        .other()
                        .you_own(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::create_tokens(
                        token("lrw", token_ids::ELF_WARRIOR_1_1_GREEN),
                        1,
                    )),
                },
            )
            .with_text("Whenever another nontoken Elf is put into your graveyard from the battlefield, you may create a 1/1 green Elf Warrior creature token."),
        )
}
