use crate::helpers::*;
use crate::ids::TARIEL_RECKONER_OF_SOULS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Tariel, Reckoner of Souls: Flying, vigilance
// {T}: Choose a creature card at random from target opponent's graveyard. Put that card onto the battlefield under your control.
pub fn card() -> CardDefinition {
    let creature_cards = || {
        ObjectFilter::card_in_graveyard()
            .with_type(CardType::Creature)
            .owned_by(ControllerFilter::TargetPlayer(0))
    };
    CardDefinition::creature(TARIEL_RECKONER_OF_SOULS, "Tariel, Reckoner of Souls", "{4}{R}{W}{B}", &["Angel"], 4, 7)
        .legendary()
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(creature_cards()),
                        filter: creature_cards(),
                        count: 1,
                    }
                    .named("chosen"),
                    Effect::put_onto_battlefield(Objects::named("chosen")),
                ]),
            )
            .with_text("{T}: Choose a creature card at random from target opponent's graveyard. Put that card onto the battlefield under your control."),
        )
}
