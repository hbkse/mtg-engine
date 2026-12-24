use crate::ids::MYCOSYNTH_LATTICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;

// Mycosynth Lattice: All permanents are artifacts in addition to their other types.
// All cards that aren't on the battlefield, spells, and permanents are colorless.
// Players may spend mana as though it were mana of any color.
pub fn card() -> CardDefinition {
    let set =
        |filter, changes| Ability::Static(StaticAbility::SetCharacteristics { filter, changes });
    let colorless = || CharacteristicChanges {
        set_colors: Some(vec![]),
        ..Default::default()
    };
    CardDefinition::artifact(MYCOSYNTH_LATTICE, "Mycosynth Lattice", "{6}")
        .with_ability(set(
            ObjectFilter::permanent(),
            CharacteristicChanges {
                add_types: vec![CardType::Artifact],
                ..Default::default()
            },
        ))
        // Rule 613.1e: cards in every zone, spells and permanents.
        .with_ability(set(ObjectFilter::permanent(), colorless()))
        .with_ability(set(ObjectFilter::spell(), colorless()))
        .with_ability(set(
            ObjectFilter::card_in_hand().for_any_player(),
            colorless(),
        ))
        .with_ability(set(
            ObjectFilter::card_in_library().for_any_player(),
            colorless(),
        ))
        .with_ability(set(
            ObjectFilter::card_in_graveyard().for_any_player(),
            colorless(),
        ))
        .with_ability(set(
            ObjectFilter::card_in_exile().for_any_player(),
            colorless(),
        ))
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::spend_mana_as_though(None, None)),
        }))
}
