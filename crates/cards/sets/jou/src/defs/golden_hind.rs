use crate::ids::GOLDEN_HIND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Golden Hind: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOLDEN_HIND, "Golden Hind", "{1}{G}", &["Elk"], 2, 1)
        .with_ability(Ability::tap_for_mana(ManaType::Green))
}
