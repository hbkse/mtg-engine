use crate::helpers::*;
use crate::ids::SEEDSHIP_BROODTENDER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seedship Broodtender: When this creature enters, mill three cards. (Put the top three cards of your library into your graveyard.)
// {3}{B}{G}, Sacrifice this creature: Return target creature or Spacecraft card from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEEDSHIP_BROODTENDER,
        "Seedship Broodtender",
        "{B}{G}",
        &["Insect", "Citizen"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
        )
        .with_text("When this creature enters, mill three cards."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}{B}{G}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().any_of(vec![
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    ObjectFilter::card_in_graveyard().subtype("Spacecraft"),
                ]),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("{3}{B}{G}, Sacrifice this creature: Return target creature or Spacecraft card from your graveyard to the battlefield. Activate only as a sorcery."),
    )
}
