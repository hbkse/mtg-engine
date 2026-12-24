use crate::ids::RAL_CALLER_OF_STORMS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ral, Caller of Storms: +1: Draw a card.
// −2: Ral deals 3 damage divided as you choose among one, two, or three targets.
// −7: Draw seven cards. Ral deals 7 damage to each creature your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        RAL_CALLER_OF_STORMS,
        "Ral, Caller of Storms",
        "{4}{U}{R}",
        "Ral",
        4,
    )
    .legendary()
    .with_ability(Ability::loyalty(1, vec![], Effect::draw(1)).with_text("+1: Draw a card."))
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::any_target().divided_among_at_most(3, 3)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_text(
            "−2: Ral deals 3 damage divided as you choose among one, two, or three targets.",
        ),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::seq(vec![
                Effect::draw(7),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature().opponent_controls()),
                    amount: Amount::Fixed(7),
                },
            ]),
        )
        .with_text(
            "−7: Draw seven cards. Ral deals 7 damage to each creature your opponents control.",
        ),
    )
}
