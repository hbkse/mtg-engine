use crate::ids::INVASION_OF_TARKIR_DEFIANT_THUNDERMAW;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, DamageTo, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invasion of Tarkir: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, reveal any number of Dragon cards from your hand. When you do, this Siege deals X plus 2 damage to any other target, where X is the number of cards revealed this way. (X can be 0.)
// // Defiant Thundermaw: Flying, trample
// Whenever a Dragon you control attacks, it deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_TARKIR_DEFIANT_THUNDERMAW,
        "Invasion of Tarkir",
        "{1}{R}",
        &["Siege"],
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // Rule 701.20a: the Dragon cards are revealed.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().you_own().subtype("Dragon"),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }.named("taken"),
            Effect::SetX(Amount::named("taken")),
            Effect::Reveal(Objects::named("taken")),
            // Rule 603.12: "When you do" is a reflexive trigger, even with
            // no card revealed.
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::any_other_target(ObjectFilter::attached_self())],
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Plus(Box::new(Amount::X), 2),
                }),
            },
        ]))
        .with_text("When this Siege enters, reveal any number of Dragon cards from your hand. When you do, this Siege deals X plus 2 damage to any other target, where X is the number of cards revealed this way."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_TARKIR_DEFIANT_THUNDERMAW,
            "Defiant Thundermaw",
            "",
            &["Dragon"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Flying, Trample])
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::permanent().subtype("Dragon").you_control()),
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("Whenever a Dragon you control attacks, it deals 2 damage to any target."),
        ),
    )
}
