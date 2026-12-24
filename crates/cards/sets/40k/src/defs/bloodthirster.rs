use crate::ids::BLOODTHIRSTER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Bloodthirster: Flying, trample
// Whenever this creature deals combat damage to a player, untap it. After this phase, there is an additional combat phase.
// This creature can't attack a player it has already attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOODTHIRSTER, "Bloodthirster", "{5}{R}", &["Demon"], 6, 6)
        .with_keywords(&[Keyword::Flying, Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::Untap(Objects::This),
                    Effect::additional_combat_phase(),
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, untap it. After this phase, there is an additional combat phase."),
        )
        // Rule 508.1c: a restriction on attacking that player only, never their
        // planeswalkers.
        .with_ability(Ability::as_long_as(
            Condition::happened_this_turn(
                EventFilter::new(EventKind::Attacked)
                    .with(EventPredicate::Object(ObjectFilter::attached_self()))
                    .with(EventPredicate::ObjectAttackedPlayer(
                        PlayerRef::EachOpponent,
                    )),
            ),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttackPlayer {
                    who: Who::Opponent,
                    or_planeswalkers: false,
                },
            },
        ))
}
