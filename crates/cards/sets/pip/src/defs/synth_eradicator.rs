use crate::helpers::*;
use crate::ids::SYNTH_ERADICATOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Synth Eradicator: Haste
// Whenever this creature attacks, exile the top card of your library. You may get {E}{E} (two energy counters). If you don't, you may play that card this turn.
// {T}, Pay {E}{E}{E}: This creature deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SYNTH_ERADICATOR, "Synth Eradicator", "{2}{R}", &["Synth", "Soldier"], 3, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    })
                    .named("exiled"),
                    // "You may get {E}{E}. If you don't, you may play that
                    // card": one or the other.
                    Effect::ChoiceOf(vec![
                        Effect::energy(PlayerRef::Controller, 2).worded("Get {E}{E}"),
                        Effect::MayPlay {
                            what: Objects::named("exiled"),
                            choose: None,
                            until: PlayUntil::EndOfTurn,
                            free: false,
                            cast_only: false,
                            terms: Default::default(),
                        }.worded("You may play that card this turn"),
                    ]),
                ]),
            )
            .with_text("Whenever this creature attacks, exile the top card of your library. You may get {E}{E} (two energy counters). If you don't, you may play that card this turn."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::PayEnergy(3)],
                vec![TargetSpec::any_target()],
                Effect::damage(3, 0),
            )
            .with_text("{T}, Pay {E}{E}{E}: This creature deals 3 damage to any target."),
        )
}
