use crate::helpers::ANY_COLOR;
use crate::ids::RIFT_SOWER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Rift Sower: {T}: Add one mana of any color.
// Suspend 2—{G} (Rather than cast this card from your hand, you may pay {G} and exile it with two time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIFT_SOWER, "Rift Sower", "{2}{G}", &["Elf", "Druid"], 1, 3)
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
        .suspend(2, "{G}")
}
