use crate::helpers::*;
use crate::ids::RAKDOS_THE_MUSCLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rakdos, the Muscle: Flying, trample
// Whenever you sacrifice another creature, exile cards equal to its mana value from the top of target player's library. Until your next end step, you may play those cards, and mana of any type can be spent to cast those spells.
// Sacrifice another creature: Rakdos gains indestructible until end of turn. Tap it. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_THE_MUSCLE,
        "Rakdos, the Muscle",
        "{2}{B}{B}{R}",
        &["Demon", "Mercenary"],
        6,
        5,
    )
    .legendary()
    .with_keywords(&[Flying, Trample])
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(creatures_you_control().other()),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaValue,
                    }),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::YourNextEndStep,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        any_mana: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever you sacrifice another creature, exile cards equal to its mana value from the top of target player's library. Until your next end step, you may play those cards, and mana of any type can be spent to cast those spells."),
    )
    .with_ability(
        Ability::activated_once_per_turn(
            vec![Cost::SacrificeMatching(ObjectFilter::creature().other())],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Indestructible),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("Sacrifice another creature: Rakdos gains indestructible until end of turn. Tap it. Activate only once each turn."),
    )
}
