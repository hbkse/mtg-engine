use crate::helpers::*;
use crate::ids::SAGES_REVERIE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sage's Reverie: Enchant creature
// When this Aura enters, draw a card for each Aura you control that's attached to a creature.
// Enchanted creature gets +1/+1 for each Aura you control that's attached to a creature.
pub fn card() -> CardDefinition {
    let auras = || {
        count(
            ObjectFilter::permanent()
                .subtype("Aura")
                .you_control()
                .attached_to(ObjectFilter::creature()),
        )
    };
    CardDefinition::aura(SAGES_REVERIE, "Sage's Reverie", "{3}{W}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: auras(),
                },
            )
            .with_text("When this Aura enters, draw a card for each Aura you control that's attached to a creature."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: auras(),
            toughness: auras(),
        }))
}
