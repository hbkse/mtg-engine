use crate::ids::THE_DARKNESS_CRYSTAL;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Darkness Crystal: Black spells you cast cost {1} less to cast. If a nontoken creature an opponent controls would die, instead exile it and you gain 2 life. {4}{B}{B}, {T}: Put target creature card exiled with The Darkness Crystal onto the battlefield tapped under your control with two additional +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_DARKNESS_CRYSTAL, "The Darkness Crystal", "{2}{B}{B}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().color(Color::Black),
            amount: 1,
            per: None,
        }))
        // Rule 607.2b: the replacement exiles cards "with" this; the
        // activated ability is linked to it.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::creature().token(false).opponent_controls(),
            },
            instead: Instead::ExileWithSource(Some(Box::new(Effect::gain_life(2)))),
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{4}{B}{B}").unwrap()), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_exile()
                        .with_type(CardType::Creature)
                        .exiled_with_source(),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(2))],
                },
            )
            .with_text("{4}{B}{B}, {T}: Put target creature card exiled with The Darkness Crystal onto the battlefield tapped under your control with two additional +1/+1 counters on it."),
        )
}
