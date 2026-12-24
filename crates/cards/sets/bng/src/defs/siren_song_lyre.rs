use crate::helpers::*;
use crate::ids::SIREN_SONG_LYRE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Siren Song Lyre: Equipped creature has "{2}, {T}: Tap target creature."
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SIREN_SONG_LYRE, "Siren Song Lyre", "{2}", "{2}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{2}"), Cost::Tap],
                    vec![TargetSpec::creature()],
                    Effect::Tap(Objects::Target(0)),
                )
                .with_text("{2}, {T}: Tap target creature."),
            ),
        }),
    )
}
