use crate::ids::VOLTAIC_VISIONARY_VOLT_CHARGED_BERSERKER;
use mtg_engine_core::ability::{
    Ability, ActivatedAbility, Cost, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Voltaic Visionary: {T}: This creature deals 2 damage to you. Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.
// When you play a card exiled with this creature, transform this creature.
// // Volt-Charged Berserker: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLTAIC_VISIONARY_VOLT_CHARGED_BERSERKER,
        "Voltaic Visionary",
        "{1}{R}",
        &["Human", "Wizard"],
        3,
        1,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::Controller),
                        amount: Amount::Fixed(2),
                    },
                    // Rule 607.2a: exiled with this creature.
                    Effect::ExileWithSource(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    }).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ]),
            )
        })
        .with_text("{T}: This creature deals 2 damage to you. Exile the top card of your library. You may play that card this turn. Activate only as a sorcery."),
    )
    .with_ability(
        // Rules 607.2a / 400.7: the spell or land was a card exiled with
        // this creature.
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::cast(Who::You, ObjectFilter::spell())
                        .with(EventPredicate::PlayedExiledWithSource),
                ),
                Trigger::On(
                    EventFilter::new(EventKind::LandPlayed)
                        .by(Who::You)
                        .with(EventPredicate::PlayedExiledWithSource),
                ),
            ]),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("When you play a card exiled with this creature, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            VOLTAIC_VISIONARY_VOLT_CHARGED_BERSERKER,
            "Volt-Charged Berserker",
            "",
            &["Human", "Berserker"],
            4,
            3,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        })),
    )
}
