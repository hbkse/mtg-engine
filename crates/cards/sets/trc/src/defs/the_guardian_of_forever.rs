use crate::helpers::*;
use crate::ids::THE_GUARDIAN_OF_FOREVER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// The Guardian of Forever: Defender
// {4}, Sacrifice another nontoken creature: Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_GUARDIAN_OF_FOREVER, "The Guardian of Forever", "{3}", &["Construct"], 0, 6)
        .legendary()
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{4}"),
                    Cost::SacrificeMatching(creatures_you_control().other().token(false)),
                ],
                vec![],
                // Rules 603.7c / 400.7j: the card the sacrificed creature
                // became, while it stays where it went.
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::PaidForCost,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            )
            .with_text("{4}, Sacrifice another nontoken creature: Return that card to the battlefield under its owner's control at the beginning of the next end step."),
        )
}
