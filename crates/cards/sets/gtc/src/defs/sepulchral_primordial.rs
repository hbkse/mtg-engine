use crate::ids::SEPULCHRAL_PRIMORDIAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Sepulchral Primordial: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// When this creature enters, for each opponent, you may put up to one target creature card from that player's graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEPULCHRAL_PRIMORDIAL,
        "Sepulchral Primordial",
        "{5}{B}{B}",
        &["Avatar"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Intimidate])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .owned_by(ControllerFilter::Opponent),
            )
            .up_to(Amount::Fixed(1))],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("When this creature enters, for each opponent, you may put up to one target creature card from that player's graveyard onto the battlefield under your control."),
    )
}
