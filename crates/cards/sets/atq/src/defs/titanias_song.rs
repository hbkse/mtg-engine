use crate::ids::TITANIAS_SONG;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Titania's Song: Each noncreature artifact loses all abilities and becomes an artifact creature with power and toughness each equal to its mana value. If this enchantment leaves the battlefield, this effect continues until end of turn.
pub fn card() -> CardDefinition {
    // Rules 613.4b / 611.3a: base power and toughness computed for each
    // artifact it affects.
    let mana_value = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    let song = StaticAbility::SetCharacteristics {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .not_type(CardType::Creature),
        changes: CharacteristicChanges {
            lose_all_abilities: true,
            add_types: vec![CardType::Creature],
            set_base_pt_amounts: Some((mana_value(), mana_value())),
            ..Default::default()
        },
    };
    CardDefinition::enchantment(TITANIAS_SONG, "Titania's Song", "{3}{G}")
        .with_ability(Ability::Static(song.clone()))
        .with_ability(Ability::Static(StaticAbility::ContinuesUntilEndOfTurn {
            effect: Box::new(song),
        }))
}
