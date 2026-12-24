use crate::ids::OPALESCENCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Opalescence: Each other non-Aura enchantment is a creature in addition to its other types and has base power and base toughness each equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OPALESCENCE, "Opalescence", "{2}{W}{W}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .not_subtype("Aura")
                .other(),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt_amounts: Some((
                    Amount::Quantity {
                        of: Objects::Affected,
                        what: Quantity::ManaValue,
                    },
                    Amount::Quantity {
                        of: Objects::Affected,
                        what: Quantity::ManaValue,
                    },
                )),
                ..Default::default()
            },
        }),
    )
}
