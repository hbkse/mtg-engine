use crate::helpers::ice_age::only_if;
use crate::helpers::*;
use crate::ids::CAPRICOPIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Capricopian: This creature enters with X +1/+1 counters on it.
// {2}: Put a +1/+1 counter on this creature, then you may reselect which player this creature is attacking. Only the player this creature is attacking may activate this ability and only during the declare attackers step. (It can't attack its controller.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAPRICOPIAN, "Capricopian", "{X}{G}", &["Goat", "Hydra"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            only_if(
                Ability::activated(
                    vec![mana("{2}")],
                    vec![],
                    Effect::seq(vec![
                        plus_one_counter(Objects::This),
                        // Rule 508.7: a choice that includes the player it's
                        // attacking.
                        Effect::ReselectAttackedPlayer(Objects::This),
                    ]),
                )
                // Rule 602.1b: with two players, the player it's attacking is
                // its controller's opponent, while it's attacking a player.
                .activated_by(Activator::Opponents),
                Condition::All(vec![
                    Condition::DuringStep(mtg_engine_core::turn::Step::DeclareAttackers),
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::creature().attacking_player(ControllerFilter::Any),
                    },
                ]),
            )
            .with_text("{2}: Put a +1/+1 counter on this creature, then you may reselect which player this creature is attacking. Only the player this creature is attacking may activate this ability and only during the declare attackers step."),
        )
}
