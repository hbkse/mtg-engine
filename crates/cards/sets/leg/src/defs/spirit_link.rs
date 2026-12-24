use crate::ids::SPIRIT_LINK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Spirit Link: Enchant creature (Target a creature as you cast this. This card enters attached to that creature.)
// Whenever enchanted creature deals damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SPIRIT_LINK, "Spirit Link", "{W}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            // Rule 603.2c: once for each damage event, on all the damage
            // the creature dealt in it.
            Trigger::On(
                EventFilter::new(EventKind::SourceDealtDamage).source(ObjectFilter::attached()),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever enchanted creature deals damage, you gain that much life."),
    )
}
