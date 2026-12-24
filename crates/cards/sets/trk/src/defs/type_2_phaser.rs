use crate::helpers::*;
use crate::ids::TYPE_2_PHASER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Type-2 Phaser: When this Equipment enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Equipped creature gets +3/+0.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TYPE_2_PHASER, "Type-2 Phaser", "{2}", "{3}")
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
                tap_and_stun(Objects::Target(0)),
            )
            .with_text("When this Equipment enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)"),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
}
