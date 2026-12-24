use crate::ids::CRABOMINATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crabomination: Emerge from artifact {5}{B}{B} (You may cast this spell by sacrificing an artifact and paying the emerge cost reduced by that artifact's mana value.)
// When this creature enters, target opponent exiles the top card of their library, a card at random from their graveyard, and a card at random from their hand. You may cast a spell from among cards exiled this way without paying its mana cost.
pub fn card() -> CardDefinition {
    let at_random = |from: ObjectFilter| Effect::ChooseAtRandom {
        among: Objects::Matching(from.owned_by(ControllerFilter::TargetPlayer(0))),
        filter: ObjectFilter::in_zone(FilterZone::Any),
        count: 1,
    };
    CardDefinition::creature(CRABOMINATION, "Crabomination", "{4}{B}{B}", &["Crab", "Demon"], 5, 5)
        .with_ability(Ability::emerge_from(
            ObjectFilter::permanent().with_type(CardType::Artifact),
            "{5}{B}{B}",
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    at_random(ObjectFilter::card_in_graveyard()).named("random"),
                    at_random(ObjectFilter::card_in_hand()).joining("random"),
                    // One instruction exiles all three.
                    Effect::exile(Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::card_in_library()
                            .owned_by(ControllerFilter::TargetPlayer(0))
                            .top_of_library(),
                        ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("random")),
                    ])))
                    .named("exiled"),
                    Effect::cast_any_number(Objects::named("exiled"), true).cast_up_to(1),
                ]),
            )
            .with_text("When this creature enters, target opponent exiles the top card of their library, a card at random from their graveyard, and a card at random from their hand. You may cast a spell from among cards exiled this way without paying its mana cost."),
        )
}
