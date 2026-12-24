use crate::helpers::*;
use crate::ids::DUNGEON_DESCENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Dungeon Descent: This land enters tapped.
// {T}: Add {C}.
// {4}, {T}, Tap an untapped legendary creature you control: Venture into the dungeon. Activate only as a sorcery. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::land(DUNGEON_DESCENT, "Dungeon Descent")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{4}"),
                    Cost::Tap,
                    Cost::tap_matching(ObjectFilter::creature()
                            .supertype(Supertype::Legendary)
                            .you_control()
                            .tapped(false), 1),
                ],
                vec![],
                Effect::venture(),
            )
            .with_text("{4}, {T}, Tap an untapped legendary creature you control: Venture into the dungeon. Activate only as a sorcery."),
        )
}
