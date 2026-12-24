use crate::helpers::*;
use crate::ids::JAYA_BALLARD_TASK_MAGE;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jaya Ballard, Task Mage: {R}, {T}, Discard a card: Destroy target blue permanent.
// {1}{R}, {T}, Discard a card: Jaya Ballard deals 3 damage to any target. A creature dealt damage this way can't be regenerated this turn.
// {5}{R}{R}, {T}, Discard a card: Jaya Ballard deals 6 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JAYA_BALLARD_TASK_MAGE,
        "Jaya Ballard, Task Mage",
        "{1}{R}{R}",
        &["Human", "Spellshaper"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{R}")), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::object(
                ObjectFilter::permanent().color(Color::Blue),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{R}, {T}, Discard a card: Destroy target blue permanent."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{1}{R}")), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::damage(3, 0).named("damaged"),
                Effect::restrict(
                    Objects::Matching(ObjectFilter::creature().among(Objects::named("damaged"))),
                    Restriction::CantBeRegenerated,
                ),
            ]),
        )
        .with_text("{1}{R}, {T}, Discard a card: Jaya Ballard deals 3 damage to any target. A creature dealt damage this way can't be regenerated this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{5}{R}{R}")), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature()),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::Fixed(6),
            },
        )
        .with_text("{5}{R}{R}, {T}, Discard a card: Jaya Ballard deals 6 damage to each creature and each player."),
    )
}
