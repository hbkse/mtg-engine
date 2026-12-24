use crate::ids::BOOBY_TRAP;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Booby Trap: As this artifact enters, choose an opponent and a card name other than a basic land card name.
// The chosen player reveals each card they draw.
// When the chosen player draws a card with the chosen name, sacrifice this artifact. If you do, this artifact deals 10 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOOBY_TRAP, "Booby Trap", "{6}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::NotBasicLandCardName,
        ))
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::ChosenPlayer,
            ability: Box::new(StaticAbility::RevealEachCardDrawn),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Drew)
                        .with(EventPredicate::PlayerIs(PlayerRef::ChosenPlayer))
                        .object(ObjectFilter::card_in_hand().chosen_name()),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::when(
                        Condition::YouSacrificedThisWay,
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::ChosenPlayer),
                            amount: Amount::Fixed(10),
                        },
                    ),
                ]),
            )
            .with_text("When the chosen player draws a card with the chosen name, sacrifice this artifact. If you do, this artifact deals 10 damage to that player."),
        )
}
