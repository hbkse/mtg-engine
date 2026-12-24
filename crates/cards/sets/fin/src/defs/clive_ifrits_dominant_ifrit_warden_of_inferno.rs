use crate::helpers::*;
use crate::ids::CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, Effect, ManaProduce, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::mana::{Color, ManaType::Red};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Clive, Ifrit's Dominant: When Clive enters, you may discard your hand, then draw cards equal to your devotion to red. (Each {R} in the mana costs of permanents you control counts toward your devotion to red.)
// {4}{R}{R}, {T}: Exile Clive, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery.
// // Ifrit, Warden of Inferno: (As this Saga enters and after your draw step, add a lore counter.)
// I — Lunge — Ifrit fights up to one other target creature.
// II, III — Brimstone — Add {R}{R}{R}{R}. If Ifrit has three or more lore counters on it, exile it, then return it to the battlefield (front face up).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO,
        "Clive, Ifrit's Dominant",
        "{4}{R}{R}",
        &["Human", "Noble", "Warrior"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Devotion(vec![Color::Red]),
                },
            ])),
        })
        .with_text("When Clive enters, you may discard your hand, then draw cards equal to your devotion to red."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{4}{R}{R}"), mtg_engine_core::ability::Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::put_onto_battlefield_transformed(Objects::named("exiled"), PlayerRef::OwnerOfThis, None),
            ]),
        )
        .with_text("{4}{R}{R}, {T}: Exile Clive, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::saga(
            CLIVE_IFRITS_DOMINANT_IFRIT_WARDEN_OF_INFERNO,
            "Ifrit, Warden of Inferno",
            "",
        )
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Demon"])
        .with_pt(9, 9)
        .legendary()
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::creature().other().optional()],
                Effect::Fight {
                    a: Objects::This,
                    b: Objects::Target(0),
                },
            )
            .with_text("I — Lunge — Ifrit fights up to one other target creature."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![],
                Effect::seq(vec![
                    Effect::produce(ManaProduce::Fixed(vec![Red, Red, Red, Red])),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(CounterKind::lore()),
                            },
                            n: 3,
                        },
                        Effect::seq(vec![
                            Effect::exile(Objects::This).named("exiled"),
                            Effect::PutOntoBattlefield {
                                what: Objects::named("exiled"),
                                owner_controls: true,
                                tapped: false,
                                counters: vec![],
                                under: None,
                                attached_to: None,
                            },
                        ]),
                    ),
                ]),
            )
            .with_text("II, III — Brimstone — Add {R}{R}{R}{R}. If Ifrit has three or more lore counters on it, exile it, then return it to the battlefield (front face up)."),
        ),
    )
}
