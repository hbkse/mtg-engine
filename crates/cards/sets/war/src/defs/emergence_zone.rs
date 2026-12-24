use crate::helpers::*;
use crate::ids::EMERGENCE_ZONE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Emergence Zone: {T}: Add {C}.
// {1}, {T}, Sacrifice this land: You may cast spells this turn as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::land(EMERGENCE_ZONE, "Emergence Zone")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(
                    StaticAbility::CastAsThoughFlash {
                        spells: ObjectFilter::spell(),
                    },
                )]),
            )
            .with_text("{1}, {T}, Sacrifice this land: You may cast spells this turn as though they had flash."),
        )
}
