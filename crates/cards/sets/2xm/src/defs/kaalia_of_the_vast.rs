use crate::ids::KAALIA_OF_THE_VAST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Kaalia of the Vast: Flying
// Whenever Kaalia attacks an opponent, you may put an Angel, Demon, or Dragon creature card from your hand onto the battlefield tapped and attacking that opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAALIA_OF_THE_VAST, "Kaalia of the Vast", "{1}{R}{W}{B}", &["Human", "Cleric"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                // Rule 508.1b: attacking the player, not a planeswalker or
                // battle.
                Trigger::On(
                    EventFilter::new(EventKind::Attacked)
                        .object(ObjectFilter::attached_self())
                        .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::EachOpponent)),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_hand()
                            .you_own()
                            .with_type(CardType::Creature)
                            .subtype("Angel")
                            .subtype("Demon")
                            .subtype("Dragon"),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }
                    .named("entered"),
                    // Rule 508.4: attacking that opponent, with two players
                    // the only one; never declared as an attacker.
                    Effect::PutIntoCombatAttackingPlayer {
                        what: Objects::named("entered"),
                        player: PlayerRef::EachOpponent,
                    },
                ]),
            )
            .with_text("Whenever Kaalia attacks an opponent, you may put an Angel, Demon, or Dragon creature card from your hand onto the battlefield tapped and attacking that opponent."),
        )
}
