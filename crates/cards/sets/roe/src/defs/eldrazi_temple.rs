use crate::helpers::*;
use crate::ids::ELDRAZI_TEMPLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Eldrazi Temple: {T}: Add {C}.
// {T}: Add {C}{C}. Spend this mana only to cast colorless Eldrazi spells or activate abilities of colorless Eldrazi.
pub fn card() -> CardDefinition {
    CardDefinition::land(ELDRAZI_TEMPLE, "Eldrazi Temple")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Colorless, ManaType::Colorless]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().subtype("Eldrazi").colorless()),
                abilities_of: Some(
                    // Ruling: only abilities of colorless Eldrazi on the battlefield.
                    ObjectFilter::permanent().subtype("Eldrazi").colorless(),
                ),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
}
