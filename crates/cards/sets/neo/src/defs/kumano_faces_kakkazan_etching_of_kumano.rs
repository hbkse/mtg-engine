use crate::helpers::*;
use crate::ids::KUMANO_FACES_KAKKAZAN_ETCHING_OF_KUMANO;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword::Haste, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Kumano Faces Kakkazan: (As this Saga enters and after your draw step, add a lore counter.)
// I — This Saga deals 1 damage to each opponent and each planeswalker they control.
// II — When you next cast a creature spell this turn, that creature enters with an additional +1/+1 counter on it.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Etching of Kumano: Haste
// If a creature dealt damage this turn by a source you controlled would die, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        KUMANO_FACES_KAKKAZAN_ETCHING_OF_KUMANO,
        "Kumano Faces Kakkazan",
        "{R}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Players(PlayerRef::EachOpponent),
                    DamageTo::Each(planeswalker().opponent_controls()),
                ]),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("I — This Saga deals 1 damage to each opponent and each planeswalker they control."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            // Rule 603.7a: a delayed triggered ability.
            Effect::Delayed {
                at: DelayedAt::YouNextCast(ObjectFilter::spell().with_type(CardType::Creature)),
                effect: Box::new(Effect::gain_ability(
                    Objects::Triggering,
                    Ability::Static(StaticAbility::EntersWithCounters {
                        filter: ObjectFilter::attached_self(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                        condition: None,
                    }),
                )),
                targets: vec![],
                this_turn: true,
            },
        )
        .with_text("II — When you next cast a creature spell this turn, that creature enters with an additional +1/+1 counter on it."),
    )
    .with_ability(
        // Rule 712.11a: it returns with its back face up.
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            KUMANO_FACES_KAKKAZAN_ETCHING_OF_KUMANO,
            "Etching of Kumano",
            "",
            &["Human", "Shaman"],
            2,
            2,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Haste])
        // Rule 614.1a.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::creature().events_this_turn(
                    EventFilter::new(EventKind::DamageDealt)
                        .with(EventPredicate::SourceControlledThen(Who::You)),
                    EventRole::Object,
                ),
            },
            instead: Instead::Exile,
        })),
    )
}
