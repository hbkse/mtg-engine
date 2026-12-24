use crate::ids::NISSA_STEWARD_OF_ELEMENTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;
// +2: Scry 2.
// 0: Look at the top card of your library. If it's a land card or a creature card with mana value less than or equal to the number of loyalty counters on Nissa, you may put that card onto the battlefield.
// −6: Untap up to two target lands you control. They become 5/5 Elemental creatures with flying and haste until end of turn. They're still lands.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        NISSA_STEWARD_OF_ELEMENTS,
        "Nissa, Steward of Elements",
        "{X}{G}{U}",
        "Nissa",
        0,
    )
    .legendary()
    // Rules 306.5b / 107.3m: loyalty X.
    .with_loyalty_x()
    .with_ability(Ability::loyalty(2, vec![], Effect::scry(2)).with_text("+2: Scry 2."))
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(1),
                filter: ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .max_mana_value_amount(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(CounterKind::Loyalty),
                        }),
                ]),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("0: Look at the top card of your library. If it's a land card or a creature card with mana value less than or equal to the number of loyalty counters on Nissa, you may put that card onto the battlefield."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land).you_control())
                .up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Untap(Objects::EachTarget),
                Effect::Continuous {
                    what: Objects::EachTarget,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".into()],
                        set_base_pt: Some((5, 5)),
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Flying),
                            Ability::Keyword(Keyword::Haste),
                        ],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            ]),
        )
        .with_text("−6: Untap up to two target lands you control. They become 5/5 Elemental creatures with flying and haste until end of turn. They're still lands."),
    )
}
