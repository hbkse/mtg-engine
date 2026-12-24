use crate::helpers::*;
use crate::ids::COBRA_TRAP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cobra Trap: If a noncreature permanent under your control was destroyed this turn by a spell or ability an opponent controlled, you may pay {G} rather than pay this spell's mana cost.
// Create four 1/1 green Snake creature tokens.
pub fn card() -> CardDefinition {
    // Rules 701.8a / 603.2 / 603.10a: the permanent as it last existed,
    // under your control, destroyed by an opponent's spell or ability.
    let destroyed = EventFilter::new(EventKind::Destroyed)
        .object(ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Creature))
        .with(EventPredicate::Player(Who::You))
        .with(EventPredicate::CauseControlledBy(Who::Opponent));
    CardDefinition::instant(COBRA_TRAP, "Cobra Trap", "{4}{G}{G}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{G}"),
            condition: Some(Condition::happened_this_turn(destroyed)),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::create_tokens(token("zen", token_ids::SNAKE_1_1_GREEN), 4),
        )
}
