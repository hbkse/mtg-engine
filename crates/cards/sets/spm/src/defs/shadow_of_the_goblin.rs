use crate::helpers::*;
use crate::ids::SHADOW_OF_THE_GOBLIN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Shadow of the Goblin: Unreliable Visions — At the beginning of your first main phase, discard a card. If you do, draw a card.
// Undying Vengeance — Whenever you play a land or cast a spell from anywhere other than your hand, this enchantment deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    // A land is played from the hand or, with permission, from the
    // graveyard, exile or library (rule 305.1).
    let land_from = |zone| {
        Trigger::On(
            EventFilter::new(EventKind::LandPlayed)
                .by(Who::You)
                .from(zone),
        )
    };
    CardDefinition::enchantment(SHADOW_OF_THE_GOBLIN, "Shadow of the Goblin", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                Effect::seq(vec![
                    discard(1).named("discarded"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("discarded"),
                            n: 1,
                        },
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("Unreliable Visions — At the beginning of your first main phase, discard a card. If you do, draw a card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    land_from(FilterZone::Graveyard),
                    land_from(FilterZone::Exile),
                    land_from(FilterZone::Library),
                    Trigger::you_cast(ObjectFilter::spell().not_cast_from_hand()),
                ]),
                vec![],
                damage_each_opponent(1),
            )
            .with_text("Undying Vengeance — Whenever you play a land or cast a spell from anywhere other than your hand, this enchantment deals 1 damage to each opponent."),
        )
}
