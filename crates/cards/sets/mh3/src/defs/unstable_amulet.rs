use crate::helpers::*;
use crate::ids::UNSTABLE_AMULET;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Unstable Amulet: When this artifact enters, you get {E}{E} (two energy counters).
// Whenever you cast a spell from anywhere other than your hand, this artifact deals 1 damage to each opponent.
// {T}, Pay {E}{E}: Exile the top card of your library. You may play it until you exile another card with this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UNSTABLE_AMULET, "Unstable Amulet", "{1}{R}")
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
                .with_text("When this artifact enters, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().not_cast_from_hand()),
                vec![],
                each_opponent_damage(1),
            )
            .with_text("Whenever you cast a spell from anywhere other than your hand, this artifact deals 1 damage to each opponent."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::PayEnergy(2)],
                vec![],
                Effect::seq(vec![
                    Effect::ExileWithSource(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    })
                    .named("exiled"),
                    // Rules 611.2a, 607.2a: until its linked ability exiles
                    // another card with it.
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::UntilSourceExilesAnother,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ]),
            )
            .with_text("{T}, Pay {E}{E}: Exile the top card of your library. You may play it until you exile another card with this artifact."),
        )
}
