use crate::ids::LEORI_SPARKTOUCHED_HUNTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Leori, Sparktouched Hunter: Flying, vigilance
// Whenever Leori deals combat damage to a player, choose a planeswalker type. Until end of turn, whenever you activate an ability of a planeswalker of that type, copy that ability. You may choose new targets for the copies.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEORI_SPARKTOUCHED_HUNTER,
        "Leori, Sparktouched Hunter",
        "{U}{R}{W}",
        &["Elemental", "Cat"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                Effect::ChoosePlaneswalkerType,
                // Rule 603.7b: a delayed triggered ability that triggers each
                // time until the turn ends.
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::On(
                        EventFilter::new(EventKind::AbilityActivated)
                            .by(Who::You)
                            .with(EventPredicate::Source(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .with_type(CardType::Planeswalker)
                                    .chosen_type(),
                            )),
                    ))),
                    Effect::CopyAbility {
                        target: Objects::TriggeringOther,
                    },
                ),
            ]),
        )
        .with_text("Whenever Leori deals combat damage to a player, choose a planeswalker type. Until end of turn, whenever you activate an ability of a planeswalker of that type, copy that ability. You may choose new targets for the copies."),
    )
}
