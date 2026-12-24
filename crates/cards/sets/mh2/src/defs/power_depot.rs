use crate::helpers::*;
use crate::ids::POWER_DEPOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Power Depot: This land enters tapped.
// {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast artifact spells or activate abilities of artifacts.
// Modular 1
pub fn card() -> CardDefinition {
    CardDefinition::land(POWER_DEPOT, "Power Depot")
        .also_type(CardType::Artifact)
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            tap_mana_ability(Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                },
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
                    // Ruling: not abilities of artifact cards in other zones.
                    abilities_of: Some(artifact()),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            })
            .with_text("{T}: Add one mana of any color. Spend this mana only to cast artifact spells or activate abilities of artifacts."),
        )
        // Rule 702.43a, without the reminder text's "this creature".
        .with_ability(Ability::modular(1).remove(0))
        .with_ability(Ability::modular(1).remove(1).with_text("Modular 1"))
}
