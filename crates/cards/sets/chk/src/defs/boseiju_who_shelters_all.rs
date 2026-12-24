use crate::helpers::*;
use crate::ids::BOSEIJU_WHO_SHELTERS_ALL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaRider;
use mtg_engine_core::mana::ManaType;

// Boseiju, Who Shelters All: Boseiju enters tapped.
// {T}, Pay 2 life: Add {C}. If that mana is spent on an instant or sorcery spell, that spell can't be countered.
pub fn card() -> CardDefinition {
    CardDefinition::land(BOSEIJU_WHO_SHELTERS_ALL, "Boseiju, Who Shelters All")
        .legendary()
        .with_ability(Ability::enters_tapped())
        // Rules 106.6 / 101.2: the spell it's spent on can't be countered.
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::PayLife(2)],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
                restriction: None,
                rider: Some(ManaRider::SpellCantBeCountered {
                    spells: instant_or_sorcery_spell(),
                }),
                persistent: false,
            },
        ))
}
