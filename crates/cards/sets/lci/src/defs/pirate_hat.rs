use crate::helpers::*;
use crate::ids::PIRATE_HAT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Pirate Hat: Equipped creature gets +1/+1 and has "Whenever this creature attacks, draw a card, then discard a card."
// Equip Pirate {1}
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(PIRATE_HAT, "Pirate Hat", "{1}{U}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::when_attacks(draw_then_discard(1, 1))
                    .with_text("Whenever this creature attacks, draw a card, then discard a card."),
            ),
        }))
        .with_ability(Ability::EquipQuality {
            cost: cost("{1}"),
            filter: ObjectFilter::creature().subtype("Pirate"),
        })
}
