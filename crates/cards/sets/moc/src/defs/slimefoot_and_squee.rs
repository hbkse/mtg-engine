use crate::helpers::*;
use crate::ids::SLIMEFOOT_AND_SQUEE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Slimefoot and Squee: Whenever Slimefoot and Squee enters or attacks, create a 1/1 green Saproling creature token.
// {1}{B}{R}{G}, Sacrifice a Saproling: Return this card and up to one other target creature card from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        SLIMEFOOT_AND_SQUEE,
        "Slimefoot and Squee",
        "{B}{R}{G}",
        &["Fungus", "Goblin"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::create_tokens(token("dmu", token_ids::SAPROLING), 1),
        )
        .with_text("Whenever Slimefoot and Squee enters or attacks, create a 1/1 green Saproling creature token."),
    )
    // Rule 113.6m: "return this card from your graveyard" functions there.
    .with_ability(
        activated(
            vec![
                mana("{1}{B}{R}{G}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent().subtype("Saproling").you_control(),
                ),
            ],
            vec![TargetSpec::object(creature_card_in_your_graveyard().other()).optional()],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .any_of(vec![any().this(), any().with(Predicate::IsTarget(0))]),
            )),
            true,
            true,
            None,
        )
        .with_text("{1}{B}{R}{G}, Sacrifice a Saproling: Return this card and up to one other target creature card from your graveyard to the battlefield. Activate only as a sorcery."),
    )
}
