use crate::helpers::*;
use crate::ids::DAWN_BLESSED_PENNANT;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dawn-Blessed Pennant: As this artifact enters, choose Elemental, Elf, Faerie, Giant, Goblin, Kithkin, Merfolk, or Treefolk.
// Whenever a permanent you control of the chosen type enters, you gain 1 life.
// {2}, {T}, Sacrifice this artifact: Return target card of the chosen type from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DAWN_BLESSED_PENNANT, "Dawn-Blessed Pennant", "{1}")
        .with_ability(Ability::as_enters_choose_among(
            EnterChoiceKind::CreatureType,
            &[
                "Elemental",
                "Elf",
                "Faerie",
                "Giant",
                "Goblin",
                "Kithkin",
                "Merfolk",
                "Treefolk",
            ],
        ))
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().you_control().chosen_type()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text(
                "Whenever a permanent you control of the chosen type enters, you gain 1 life.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_own().chosen_type(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: Return target card of the chosen type from your graveyard to your hand."),
        )
}
