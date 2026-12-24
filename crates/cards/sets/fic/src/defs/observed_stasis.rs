use crate::helpers::*;
use crate::ids::OBSERVED_STASIS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Observed Stasis: Flash
// Enchant creature an opponent controls
// When this Aura enters, remove enchanted creature from combat. Then draw a card for each tapped creature its controller controls.
// Enchanted creature loses all abilities and can't attack or block.
pub fn card() -> CardDefinition {
    CardDefinition::aura(OBSERVED_STASIS, "Observed Stasis", "{3}{U}", opponents_creature())
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                // Rule 506.4: it stays tapped (ruling).
                Effect::RemoveFromCombat(Objects::Attached),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(
                        ObjectFilter::creature()
                            .tapped(true)
                            .controlled_by_controller_of_attached(),
                    ),
                },
            ]),
        )
        .with_text("When this Aura enters, remove enchanted creature from combat. Then draw a card for each tapped creature its controller controls."),
    )
    .with_ability(becomes(CharacteristicChanges {
        lose_all_abilities: true,
        ..Default::default()
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
}
