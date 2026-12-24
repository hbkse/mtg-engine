use crate::helpers::*;
use crate::ids::LYS_ALANA_DIGNITARY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Green;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Lys Alana Dignitary: As an additional cost to cast this spell, behold an Elf or pay {2}. (To behold an Elf, choose an Elf you control or reveal an Elf card from your hand.)
// {T}: Add {G}{G}. Activate only if there is an Elf card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LYS_ALANA_DIGNITARY,
        "Lys Alana Dignitary",
        "{1}{G}",
        &["Elf", "Advisor"],
        2,
        3,
    )
    .with_ability(Ability::AdditionalCost(Cost::BeholdOrPay {
        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Elf"),
        mana: cost("{2}"),
    }))
    // Rules 605.1a, 602.5b: a mana ability with an activation restriction.
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        condition: Some(one_exists(
            ObjectFilter::card_in_graveyard().you_own().subtype("Elf"),
        )),
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![Green, Green])),
        )
    }))
}
