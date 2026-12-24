use crate::ids::THE_CLONE_SAGA;
use mtg_engine_core::ability::{
    Ability, CopyExceptions, DamageRecipient, EnterChoiceKind, Trigger, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// The Clone Saga: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Surveil 3.
// II — When you next cast a creature spell this turn, copy it, except the copy isn't legendary.
// III — Choose a card name. Whenever a creature with the chosen name deals combat damage to a player this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_CLONE_SAGA, "The Clone Saga", "{3}{U}")
        .with_ability(
            Ability::chapter(&[1], vec![], Effect::surveil(3)).with_text("I — Surveil 3."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::delayed(
                    DelayedAt::YouNextCast(ObjectFilter::spell().with_type(Creature)),
                    Effect::copy_spell_same_targets(Objects::Triggering).copy_except(CopyExceptions {
                            not_legendary: true,
                            ..Default::default()
                        }),
                )
                .this_turn(),
            )
            .with_text("II — When you next cast a creature spell this turn, copy it, except the copy isn't legendary."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCardName(EnterChoiceKind::CardName),
                    Effect::delayed(
                        DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                            ObjectFilter::creature().chosen_name(),
                            Some(true),
                            DamageRecipient::Player(Who::Any),
                        ))),
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("III — Choose a card name. Whenever a creature with the chosen name deals combat damage to a player this turn, draw a card."),
        )
}
