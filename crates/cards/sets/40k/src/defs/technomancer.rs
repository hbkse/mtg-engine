use crate::helpers::*;
use crate::ids::TECHNOMANCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{Predicate, Together};

// Technomancer: When this creature enters, mill three cards, then return any number of artifact creature cards with total mana value 6 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TECHNOMANCER,
        "Technomancer",
        "{5}{B}{B}",
        &["Necron", "Wizard"],
        5,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: creature_card_in_your_graveyard()
                        .with(Predicate::Type(vec![CardType::Artifact])),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![Together::TotalManaValueAtMost(Amount::Fixed(6))],
                },
            ]),
        )
        .with_text("When this creature enters, mill three cards, then return any number of artifact creature cards with total mana value 6 or less from your graveyard to the battlefield."),
    )
}
