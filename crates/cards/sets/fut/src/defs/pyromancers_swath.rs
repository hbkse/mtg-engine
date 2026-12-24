use crate::ids::PYROMANCERS_SWATH;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Pyromancer's Swath: If an instant or sorcery source you control would deal damage to a permanent or player, it deals that much damage plus 2 to that permanent or player instead.
// At the beginning of each end step, discard your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PYROMANCERS_SWATH, "Pyromancer's Swath", "{2}{R}")
        // Rule 614.1a.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                source: ObjectFilter::spell()
                    .you_control()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
                opponents_only: false,
                combat: None,
                to: None,
                to_player: None,
            },
            instead: Instead::plus(2),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![],
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
            )
            .with_text("At the beginning of each end step, discard your hand."),
        )
}
