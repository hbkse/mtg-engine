use crate::helpers::*;
use crate::ids::GUARDIAN_IDOL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Guardian Idol: This artifact enters tapped.
// {T}: Add {C}.
// {2}: This artifact becomes a 2/2 Golem artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GUARDIAN_IDOL, "Guardian Idol", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(vec![mana("{2}")], vec![], animates("Golem", 2, 2, &[])).with_text(
                "{2}: This artifact becomes a 2/2 Golem artifact creature until end of turn.",
            ),
        )
}
