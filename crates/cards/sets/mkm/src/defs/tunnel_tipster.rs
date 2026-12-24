use crate::helpers::*;
use crate::ids::TUNNEL_TIPSTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tunnel Tipster: At the beginning of your end step, if a face-down creature entered the battlefield under your control this turn, put a +1/+1 counter on this creature.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TUNNEL_TIPSTER, "Tunnel Tipster", "{1}{G}", &["Mole", "Scout"], 1, 1)
        .with_ability(Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::happened_this_turn(
                EventFilter::new(EventKind::Entered)
                    .by(Who::You)
                    .with(EventPredicate::EnteredFaceDown)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature)),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("At the beginning of your end step, if a face-down creature entered the battlefield under your control this turn, put a +1/+1 counter on this creature."))
        .with_ability(tap_mana_ability(Effect::add_mana(ManaType::Green)))
}
