use crate::ids::LIVEWIRE_LASH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Livewire Lash: Equipped creature gets +2/+0 and has "Whenever this creature becomes the target of a spell, this creature deals 2 damage to any target."
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(LIVEWIRE_LASH, "Livewire Lash", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::On(
                        EventFilter::new(EventKind::Targeted)
                            .object(ObjectFilter::attached_self())
                            .source(ObjectFilter::spell()),
                    ),
                    vec![TargetSpec::any_target()],
                    Effect::damage(2, 0),
                )
                .with_text("Whenever this creature becomes the target of a spell, this creature deals 2 damage to any target."),
            ),
        }))
}
