use crate::ids::WARS_TOLL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// War's Toll: Whenever an opponent taps a land for mana, tap all lands that player controls.
// If a creature an opponent controls attacks, all creatures that opponent controls attack if able.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WARS_TOLL, "War's Toll", "{3}{R}")
        // Rule 605.1b: it adds no mana, so it uses the stack. The land rides
        // as the extra object, its controller as the extra player.
        .with_ability(
            Ability::triggered(
                Trigger::TappedForMana(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .opponent_controls(),
                ),
                vec![],
                Effect::Tap(Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .controlled_by(ControllerFilter::TriggeringPlayer),
                )),
            )
            .with_text(
                "Whenever an opponent taps a land for mana, tap all lands that player controls.",
            ),
        )
        // Rule 508.1d.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().opponent_controls(),
            restriction: Restriction::AttacksIfAbleIfAnyAttacks(
                ObjectFilter::creature().opponent_controls(),
            ),
        }))
}
