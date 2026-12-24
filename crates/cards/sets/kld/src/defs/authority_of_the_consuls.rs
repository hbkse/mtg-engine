use crate::ids::AUTHORITY_OF_THE_CONSULS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Authority of the Consuls: Creatures your opponents control enter tapped. Whenever a creature an opponent controls enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AUTHORITY_OF_THE_CONSULS, "Authority of the Consuls", "{W}")
        .with_ability(Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::creature().opponent_controls(),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature().opponent_controls()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a creature an opponent controls enters, you gain 1 life."),
        )
}
