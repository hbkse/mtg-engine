use crate::ids::THRAN_POWER_SUIT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thran Power Suit: Equipped creature gets +1/+1 for each Aura and Equipment attached to it and has ward {2}. (Whenever equipped creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    // Includes this Equipment itself, which is attached to the creature.
    let attached = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .subtype("Aura")
                .subtype("Equipment")
                .attached_to_same_object(),
        ),
        what: Aggregate::Count,
    };
    CardDefinition::equipment(THRAN_POWER_SUIT, "Thran Power Suit", "{2}", "{2}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: attached(),
            toughness: attached(),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ward("{2}", 0)),
        }))
}
