use crate::ids::OVERWHELMING_SPLENDOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Enchant player
// Creatures enchanted player controls lose all abilities and have base power and toughness 1/1.
// Enchanted player can't activate abilities that aren't mana abilities or loyalty abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        OVERWHELMING_SPLENDOR,
        "Overwhelming Splendor",
        "{6}{W}{W}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    // Rules 613.1f / 613.4b.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::creature().controlled_by_enchanted_player(),
        changes: CharacteristicChanges {
            lose_all_abilities: true,
            set_base_pt: Some((1, 1)),
            ..Default::default()
        },
    }))
    // Rules 602.5 / 605.1a / 606.3 / 702.5d: from any zone (cycling too).
    .with_ability(Ability::Static(StaticAbility::ForPlayers {
        players: ControllerFilter::EnchantedPlayer,
        ability: Box::new(
            StaticAbility::cant_be_activated(ObjectFilter::in_zone(FilterZone::Any))
                .except_mana_and_loyalty_abilities(),
        ),
    }))
}
