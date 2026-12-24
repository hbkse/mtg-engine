use crate::helpers::*;
use crate::ids::JUGAN_DEFENDS_THE_TEMPLE_REMNANT_OF_THE_RISING_STAR;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Trample},
    StaticAbility,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jugan Defends the Temple: (As this Saga enters and after your draw step, add a lore counter.)
// I — Create a 1/1 green Human Monk creature token with "{T}: Add {G}."
// II — Put a +1/+1 counter on each of up to two target creatures.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Remnant of the Rising Star: Flying
// Whenever another creature you control enters, you may pay {X}. When you do, put X +1/+1 counters on that creature.
// As long as you control five or more modified creatures, this creature gets +5/+5 and has trample. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    let five_modified = || control_at_least(ObjectFilter::creature().modified(true), 5);
    CardDefinition::saga(
        JUGAN_DEFENDS_THE_TEMPLE_REMNANT_OF_THE_RISING_STAR,
        "Jugan Defends the Temple",
        "{2}{G}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::create_tokens(token("neo", token_ids::HUMAN_MONK), 1),
        )
        .with_text("I — Create a 1/1 green Human Monk creature token with \"{T}: Add {G}.\""),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text("II — Put a +1/+1 counter on each of up to two target creatures."),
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
            JUGAN_DEFENDS_THE_TEMPLE_REMNANT_OF_THE_RISING_STAR,
            "Remnant of the Rising Star",
            "",
            &["Dragon", "Spirit"],
            2,
            2,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                another_creature_enters(),
                vec![],
                // Rules 107.3 / 603.12: X is chosen as the cost is paid.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{X}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![],
                        effect: Box::new(Effect::PutCounters {
                            on: Objects::Triggering,
                            counter: mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                            count: Amount::X,
                        }),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever another creature you control enters, you may pay {X}. When you do, put X +1/+1 counters on that creature."),
        )
        .with_ability(Ability::as_long_as(
            five_modified(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(5),
                toughness: Amount::Fixed(5),
            },
        ))
        .with_ability(Ability::as_long_as(
            five_modified(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Trample)),
            },
        )),
    )
}
