use crate::helpers::*;
use crate::ids::HAZELS_BREWMASTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hazel's Brewmaster: Menace
// Whenever this creature enters or attacks, exile up to one target card from a graveyard and create a Food token.
// Foods you control have all activated abilities of all creature cards exiled with this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAZELS_BREWMASTER,
        "Hazel's Brewmaster",
        "{3}{B}",
        &["Squirrel", "Warlock"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
            Effect::seq(vec![
                Effect::ExileWithSource(Objects::Target(0)),
                create_food(),
            ]),
        )
        .with_text("Whenever this creature enters or attacks, exile up to one target card from a graveyard and create a Food token."),
    )
    // Rules 613.1f, 607.2a: the cards its second ability exiled.
    .with_ability(Ability::Static(
        StaticAbility::has_abilities_of(
            ObjectFilter::card_in_exile()
                .exiled_with_source()
                .with_type(CardType::Creature),
            false,
        )
        .given_to(ObjectFilter::permanent().subtype("Food").you_control()),
    ))
}
