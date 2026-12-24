use crate::helpers::*;
use crate::ids::TERRA_MAGICAL_ADEPT_ESPER_TERRA;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaType::*};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Terra, Magical Adept: When Terra enters, mill five cards. Put up to one enchantment card milled this way into your hand.
// Trance — {4}{R}{G}, {T}: Exile Terra, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery.
// // Esper Terra: (As this Saga enters and after your draw step, add a lore counter.)
// I, II, III — Create a token that's a copy of target nonlegendary enchantment you control. It gains haste. If it's a Saga, put up to three lore counters on it. Sacrifice it at the beginning of your next end step.
// IV — Add {W}{W}, {U}{U}, {B}{B}, {R}{R}, and {G}{G}. Exile Esper Terra, then return it to the battlefield (front face up).
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRA_MAGICAL_ADEPT_ESPER_TERRA,
        "Terra, Magical Adept",
        "{1}{R}{G}",
        &["Human", "Wizard", "Warrior"],
        4,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(5),
            }.named("milled"),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .among(Objects::named("milled"))
                    .with_type(CardType::Enchantment),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }.named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text("When Terra enters, mill five cards. Put up to one enchantment card milled this way into your hand."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{4}{R}{G}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::put_onto_battlefield_transformed(Objects::named("exiled"), PlayerRef::OwnerOfThis, None),
            ]),
        )
        .with_text("Trance — {4}{R}{G}, {T}: Exile Terra, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::saga(TERRA_MAGICAL_ADEPT_ESPER_TERRA, "Esper Terra", "")
            .also_type(CardType::Creature)
            .with_subtypes(&["Saga", "Wizard"])
            .with_pt(6, 6)
            .legendary()
            .with_color_indicator(&[Color::Green, Color::Red])
            .with_keywords(&[Flying])
            .with_ability(
                Ability::chapter(
                    &[1, 2, 3],
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Enchantment)
                            .not_supertype(Supertype::Legendary)
                            .you_control(),
                    )],
                    Effect::seq(vec![
                        // Rule 707.2: a copy of the enchantment.
                        Effect::CreateTokenCopies {
                            attached_to: None,
                            of: Objects::Target(0),
                            count: 1.into(),
                            extra: vec![],
                            extra_subtypes: vec![],
                            player: None,
                            except: Default::default(),
                            tapped: false,
}.named("created"),
                        // "It gains haste": an effect of this ability (rule
                        // 611.2), not a copy exception, with no duration
                        // (611.2a).
                        Effect::Continuous {
                            what: Objects::named("created"),
                            kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                                Haste,
                            ))),
                            until_end_of_turn: false,
                        },
                        Effect::when(
                            Condition::Matches {
                                what: Objects::named("created"),
                                filter: ObjectFilter::permanent().subtype("Saga"),
                            },
                            Effect::seq(vec![
                                Effect::ChooseNumber {
                                    min: 0,
                                    max: Some(Amount::Fixed(3)),
                                },
                                Effect::PutCounters {
                                    on: Objects::named("created"),
                                    counter: CounterKind::lore(),
                                    count: Amount::ChosenNumber,
                                },
                            ]),
                        ),
                        // Rule 603.7c: the delayed ability refers to the token
                        // this created, even if Esper Terra is gone.
                        Effect::Delayed {
                            at: DelayedAt::NextTime(Box::new(Trigger::your_end_step())),
                            effect: Box::new(Effect::sacrifice(Objects::named("created"))),
                            targets: vec![],
                            this_turn: false,
                        },
                    ]),
                )
                .with_text("I, II, III — Create a token that's a copy of target nonlegendary enchantment you control. It gains haste. If it's a Saga, put up to three lore counters on it. Sacrifice it at the beginning of your next end step."),
            )
            .with_ability(
                Ability::chapter(
                    &[4],
                    vec![],
                    Effect::seq(vec![
                        Effect::produce(ManaProduce::Fixed(vec![
                            White, White, Blue, Blue, Black, Black, Red, Red, Green, Green,
                        ])),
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
                )
                .with_text("IV — Add {W}{W}, {U}{U}, {B}{B}, {R}{R}, and {G}{G}. Exile Esper Terra, then return it to the battlefield (front face up)."),
            ),
    )
}
