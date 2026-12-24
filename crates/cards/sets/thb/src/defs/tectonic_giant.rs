use crate::helpers::*;
use crate::ids::TECTONIC_GIANT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Tectonic Giant: Whenever this creature attacks or becomes the target of a spell an opponent controls, choose one —
// • This creature deals 3 damage to each opponent.
// • Exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TECTONIC_GIANT,
        "Tectonic Giant",
        "{2}{R}{R}",
        &["Elemental", "Giant"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::On(
                    EventFilter::new(EventKind::Targeted)
                        .object(ObjectFilter::attached_self())
                        .by(Who::Opponent)
                        .with(EventPredicate::TargetedByAbility(false)),
                ),
            ]),
            None,
            vec![
                (
                    vec![],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: Amount::Fixed(3),
                    },
                ),
                (
                    vec![],
                    may_play_top(2, Some(1), PlayUntil::EndOfYourNextTurn),
                ),
            ],
            false,
        )
        .with_text("Whenever this creature attacks or becomes the target of a spell an opponent controls, choose one —\n• This creature deals 3 damage to each opponent.\n• Exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card."),
    )
}
