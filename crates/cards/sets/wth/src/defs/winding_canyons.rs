use crate::helpers::*;
use crate::ids::WINDING_CANYONS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Winding Canyons: {T}: Add {C}.
// {2}, {T}: You may cast creature spells this turn as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::land(WINDING_CANYONS, "Winding Canyons")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(
                    StaticAbility::CastAsThoughFlash {
                        spells: ObjectFilter::spell().with_type(CardType::Creature),
                    },
                )]),
            )
            .with_text(
                "{2}, {T}: You may cast creature spells this turn as though they had flash.",
            ),
        )
}
