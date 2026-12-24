use crate::helpers::*;
use crate::ids::SCARECRONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Scarecrone: {1}, Sacrifice a Scarecrow: Draw a card.
// {4}, {T}: Return target artifact creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCARECRONE, "Scarecrone", "{3}", &["Scarecrow"], 1, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    // Rule 109.2: any Scarecrow permanent.
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent().subtype("Scarecrow").you_control(),
                    ),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, Sacrifice a Scarecrow: Draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_control()
                        .with_type(CardType::Artifact)
                        .with(Predicate::Type(vec![CardType::Creature])),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            )
            .with_text("{4}, {T}: Return target artifact creature card from your graveyard to the battlefield."),
        )
}
