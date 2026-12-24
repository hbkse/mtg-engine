use crate::ids::CHANDRA_AWAKENED_INFERNO;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chandra, Awakened Inferno: This spell can't be countered.
// +2: Each opponent gets an emblem with "At the beginning of your upkeep, this emblem deals 1 damage to you."
// −3: Chandra deals 3 damage to each non-Elemental creature.
// −X: Chandra deals X damage to target creature or planeswalker. If a permanent dealt damage this way would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_AWAKENED_INFERNO,
        "Chandra, Awakened Inferno",
        "{4}{R}{R}",
        "Chandra",
        6,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(
        // Rule 114.2: each opponent gets one, and "you" in it is them.
        Ability::loyalty(
            2,
            vec![],
            Effect::CreateEmblem {
                abilities: vec![
                    Ability::triggered(
                        Trigger::your_upkeep(),
                        vec![],
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::Controller),
                            amount: Amount::Fixed(1),
                        },
                    )
                    .with_text("At the beginning of your upkeep, this emblem deals 1 damage to you."),
                ],
                player: PlayerRef::EachOpponent,
            },
        )
        .with_text("+2: Each opponent gets an emblem with \"At the beginning of your upkeep, this emblem deals 1 damage to you.\""),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().not_subtype("Elemental")),
                amount: Amount::Fixed(3),
            },
        )
        .with_text("−3: Chandra deals 3 damage to each non-Elemental creature."),
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                }
                .named("damaged"),
                // Rule 120.3: only a permanent actually dealt damage.
                Effect::exile_instead_of_dying(Objects::Matching(
                    ObjectFilter::permanent().among(Objects::named("damaged")),
                )),
            ]),
        )
        .with_text("−X: Chandra deals X damage to target creature or planeswalker. If a permanent dealt damage this way would die this turn, exile it instead."),
    )
}
