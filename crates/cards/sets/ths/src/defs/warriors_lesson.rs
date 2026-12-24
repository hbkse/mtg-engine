use crate::helpers::*;
use crate::ids::WARRIORS_LESSON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Warriors' Lesson: Until end of turn, up to two target creatures you control each gain "Whenever this creature deals combat damage to a player, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::instant(WARRIORS_LESSON, "Warriors' Lesson", "{G}").spell(
        vec![TargetSpec::object(creatures_you_control()).up_to(Amount::Fixed(2))],
        Effect::gain_ability(
            Objects::EachTarget,
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever this creature deals combat damage to a player, draw a card."),
        ),
    )
}
