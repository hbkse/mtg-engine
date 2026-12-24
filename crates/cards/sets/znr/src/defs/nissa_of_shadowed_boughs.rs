use crate::helpers::*;
use crate::ids::NISSA_OF_SHADOWED_BOUGHS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardSource, CharacteristicChanges, Effect, Objects, PlayerRef,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Nissa of Shadowed Boughs: Landfall — Whenever a land you control enters, put a loyalty counter on Nissa.
// +1: Untap target land you control. You may have it become a 3/3 Elemental creature with haste and menace until end of turn. It's still a land.
// −5: You may put a creature card with mana value less than or equal to the number of lands you control onto the battlefield from your hand or graveyard with two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    let lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::planeswalker(
        NISSA_OF_SHADOWED_BOUGHS,
        "Nissa of Shadowed Boughs",
        "{2}{B}{G}",
        "Nissa",
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::Loyalty,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, put a loyalty counter on Nissa."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(lands())],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::Optional {
                    effect: Box::new(Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Elemental".into()],
                            set_base_pt: Some((3, 3)),
                            add_abilities: vec![
                                Ability::Keyword(Keyword::Haste),
                                Ability::Keyword(Keyword::Menace),
                            ],
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    }),
                },
            ]),
        )
        .with_text("+1: Untap target land you control. You may have it become a 3/3 Elemental creature with haste and menace until end of turn. It's still a land."),
    )
    .with_ability(
        Ability::loyalty(
            -5,
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandAndGraveyard,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .with_type(CardType::Creature)
                        .max_mana_value_amount(count(lands())),
                    min: 0,
                    max: 1,
                    destination: mtg_engine_core::effect::CardDestination::Stay,
                    rest: mtg_engine_core::effect::RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("taken"),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(2))],
                    under: None,
                    attached_to: None,
                },
            ]),
        )
        .with_text("\u{2212}5: You may put a creature card with mana value less than or equal to the number of lands you control onto the battlefield from your hand or graveyard with two +1/+1 counters on it."),
    )
}
