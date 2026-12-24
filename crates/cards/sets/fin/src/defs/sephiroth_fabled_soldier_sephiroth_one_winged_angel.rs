use crate::helpers::*;
use crate::ids::SEPHIROTH_FABLED_SOLDIER_SEPHIROTH_ONE_WINGED_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sephiroth, Fabled SOLDIER: Whenever Sephiroth enters or attacks, you may sacrifice another creature. If you do, draw a card.
// Whenever another creature dies, target opponent loses 1 life and you gain 1 life. If this is the fourth time this ability has resolved this turn, transform Sephiroth.
// // Sephiroth, One-Winged Angel: Flying
// Super Nova — As this creature transforms into Sephiroth, One-Winged Angel, you get an emblem with "Whenever a creature dies, target opponent loses 1 life and you gain 1 life."
// Whenever Sephiroth attacks, you may sacrifice any number of other creatures. If you do, draw that many cards.
pub fn card() -> CardDefinition {
    // "Target opponent loses 1 life and you gain 1 life."
    let drain_target = || {
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
            Effect::gain_life(1),
        ])
    };
    let back = CardDefinition::creature(
        SEPHIROTH_FABLED_SOLDIER_SEPHIROTH_ONE_WINGED_ANGEL,
        "Sephiroth, One-Winged Angel",
        "",
        &["Angel", "Nightmare", "Avatar"],
        5,
        5,
    )
    .legendary()
    .with_color_indicator(&[Color::Black])
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_transforms_into(Effect::CreateEmblem {
        player: PlayerRef::Controller,
        abilities: vec![
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature()),
                vec![TargetSpec::opponent()],
                drain_target(),
            )
            .with_text("Whenever a creature dies, target opponent loses 1 life and you gain 1 life."),
        ],
    }))
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: creatures_you_control().other(),
                count: Amount::Fixed(i32::MAX),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }.named("chosen"),
            Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("sacrificed"),
            },
        ]))
        .with_text("Whenever Sephiroth attacks, you may sacrifice any number of other creatures. If you do, draw that many cards."),
    );
    CardDefinition::creature(
        SEPHIROTH_FABLED_SOLDIER_SEPHIROTH_ONE_WINGED_ANGEL,
        "Sephiroth, Fabled SOLDIER",
        "{2}{B}",
        &["Human", "Avatar", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: creatures_you_control().other(),
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever Sephiroth enters or attacks, you may sacrifice another creature. If you do, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                drain_target(),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 4,
                    },
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("Whenever another creature dies, target opponent loses 1 life and you gain 1 life. If this is the fourth time this ability has resolved this turn, transform Sephiroth."),
    )
    .with_back_face(back)
}
