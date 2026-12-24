use crate::helpers::*;
use crate::ids::SYGG_WANDERWINE_WISDOM_SYGG_WANDERBRINE_SHIELD;
use mtg_engine_core::ability::{
    Ability, DamageRecipient, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sygg, Wanderwine Wisdom: Sygg can't be blocked.
// Whenever this creature enters or transforms into Sygg, Wanderwine Wisdom, target creature gains "Whenever this creature deals combat damage to a player or planeswalker, draw a card" until end of turn.
// At the beginning of your first main phase, you may pay {W}. If you do, transform Sygg.
// // Sygg, Wanderbrine Shield: Sygg can't be blocked.
// Whenever this creature transforms into Sygg, Wanderbrine Shield, target creature you control gains protection from each color until your next turn.
// At the beginning of your first main phase, you may pay {U}. If you do, transform Sygg.
pub fn card() -> CardDefinition {
    let unblockable = || {
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        })
    };
    // "Deals combat damage to a player or planeswalker": to a player, or to
    // a permanent that's a planeswalker.
    let draws_on_combat_damage = Ability::triggered(
        Trigger::AnyOf(vec![
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::attached_self())
                    .with(EventPredicate::Combat(true))
                    .object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
            ),
        ]),
        vec![],
        Effect::draw(1),
    )
    .with_text(
        "Whenever this creature deals combat damage to a player or planeswalker, draw a card",
    );
    // Rule 702.16h: protection from each color is one protection per color.
    let protection_from_each_color = Effect::seq(
        Color::ALL
            .iter()
            .map(|c| {
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(*c)),
                )
            })
            .collect(),
    );
    CardDefinition::creature(
        SYGG_WANDERWINE_WISDOM_SYGG_WANDERBRINE_SHIELD,
        "Sygg, Wanderwine Wisdom",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(unblockable())
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::transforms_into_this()]),
            vec![TargetSpec::creature()],
            Effect::gain_ability(Objects::Target(0), draws_on_combat_damage),
        )
        .with_text("Whenever this creature enters or transforms into Sygg, Wanderwine Wisdom, target creature gains \"Whenever this creature deals combat damage to a player or planeswalker, draw a card\" until end of turn."),
    )
    .with_ability(first_main_phase_transform(
        "{W}",
        "At the beginning of your first main phase, you may pay {W}. If you do, transform Sygg.",
    ))
    .with_back_face(
        CardDefinition::creature(
            SYGG_WANDERWINE_WISDOM_SYGG_WANDERBRINE_SHIELD,
            "Sygg, Wanderbrine Shield",
            "",
            &["Merfolk", "Rogue"],
            2,
            2,
        )
        .legendary()
        .with_color_indicator(&[Color::White])
        .with_ability(unblockable())
        .with_ability(
            Ability::triggered(
                Trigger::transforms_into_this(),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::UntilYourNextTurn(Box::new(protection_from_each_color)),
            )
            .with_text("Whenever this creature transforms into Sygg, Wanderbrine Shield, target creature you control gains protection from each color until your next turn."),
        )
        .with_ability(first_main_phase_transform(
            "{U}",
            "At the beginning of your first main phase, you may pay {U}. If you do, transform Sygg.",
        )),
    )
}
