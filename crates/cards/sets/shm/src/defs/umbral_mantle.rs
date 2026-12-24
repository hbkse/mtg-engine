use crate::helpers::*;
use crate::ids::UMBRAL_MANTLE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Umbral Mantle: Equipped creature has "{3}, {Q}: This creature gets +2/+2 until end of turn." ({Q} is the untap symbol.)
// Equip {0}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(UMBRAL_MANTLE, "Umbral Mantle", "{3}", "{0}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{3}"), Cost::Untap],
                    vec![],
                    Effect::pump_self(2, 2),
                )
                .with_text("{3}, {Q}: This creature gets +2/+2 until end of turn."),
            ),
        }),
    )
}
