use crate::helpers::*;
use crate::ids::TURF_WAR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Turf War: When this enchantment enters, for each player, put a contested counter on target land that player controls.
// Whenever a creature deals combat damage to a player, if that player controls one or more lands with contested counters on them, that creature's controller gains control of one of those lands of their choice and untaps it.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    let contested = || {
        land()
            .with_counter(named("contested"))
            .controlled_by(ControllerFilter::TriggeringPlayer)
    };
    CardDefinition::enchantment(TURF_WAR, "Turf War", "{4}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                // One for each player with a land that can be the target.
                vec![
                    TargetSpec::object(land().you_control()).if_able(),
                    TargetSpec::object(land().opponent_controls())
                        .if_able()
                        .separate_word(),
                ],
                put_counters(Objects::EachTarget, named("contested"), 1),
            )
            .with_text("When this enchantment enters, for each player, put a contested counter on target land that player controls."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::deals_damage(
                    ObjectFilter::creature(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                Condition::AmountAtLeast {
                    amount: count(contested()),
                    n: 1,
                },
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::ControllerOf(That::Triggering),
                        contested(),
                        1,
                    )
                    .named("chosen"),
                    Effect::GainControl {
                        what: Objects::named("chosen"),
                        player: PlayerRef::ControllerOf(That::Triggering),
                        until_end_of_turn: false,
                    },
                    Effect::Untap(Objects::named("chosen")),
                ]),
            )
            .with_text("Whenever a creature deals combat damage to a player, if that player controls one or more lands with contested counters on them, that creature's controller gains control of one of those lands of their choice and untaps it."),
        )
}
