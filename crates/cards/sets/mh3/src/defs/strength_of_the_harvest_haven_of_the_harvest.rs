use crate::helpers::count;
use crate::ids::STRENGTH_OF_THE_HARVEST_HAVEN_OF_THE_HARVEST;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Strength of the Harvest: Enchant creature
// Enchanted creature gets +1/+1 for each creature and/or enchantment you control.
// // Haven of the Harvest: This land enters tapped.
// {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    // A creature that is also an enchantment counts once.
    let permanents = || {
        count(
            ObjectFilter::permanent()
                .any_type(&[CardType::Creature, CardType::Enchantment])
                .you_control(),
        )
    };
    CardDefinition::aura(
        STRENGTH_OF_THE_HARVEST_HAVEN_OF_THE_HARVEST,
        "Strength of the Harvest",
        "{2}{G/W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: permanents(),
        toughness: permanents(),
    }))
    .with_modal_back_face(
        CardDefinition::land(
            STRENGTH_OF_THE_HARVEST_HAVEN_OF_THE_HARVEST,
            "Haven of the Harvest",
        )
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Green,
            ManaType::White,
        ])),
    )
}
