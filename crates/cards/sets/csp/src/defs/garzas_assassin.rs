use crate::ids::GARZAS_ASSASSIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Garza's Assassin: Sacrifice this creature: Destroy target nonblack creature.
// Recover—Pay half your life, rounded up. (When another creature is put into your graveyard from the battlefield, you may pay half your life, rounded up. If you do, return this card from your graveyard to your hand. Otherwise, exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARZAS_ASSASSIN,
        "Garza's Assassin",
        "{B}{B}{B}",
        &["Human", "Assassin"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Sacrifice this creature: Destroy target nonblack creature."),
    )
    // Rule 702.59a: it functions only from the graveyard, so its own death
    // doesn't trigger it ("another creature").
    .with_ability(
        Ability::recover_with(ResolutionCost::Life {
            amount: Amount::Half {
                of: Box::new(Amount::LifeOf(PlayerRef::Controller)),
                round_up: true,
            },
        })
        .with_text("Recover—Pay half your life, rounded up."),
    )
}
