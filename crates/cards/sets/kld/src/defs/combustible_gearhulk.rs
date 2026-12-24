use crate::ids::COMBUSTIBLE_GEARHULK;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Combustible Gearhulk: First strike
// When this creature enters, target opponent may have you draw three cards. If the player doesn't, you mill three cards, then this creature deals damage to that player equal to the total mana value of those cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMBUSTIBLE_GEARHULK,
        "Combustible Gearhulk",
        "{4}{R}{R}",
        &["Construct"],
        6,
        6,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            // Rule 608.2d: the opponent chooses as it resolves.
            Effect::ChosenBy {
                chooser: PlayerRef::Target(0),
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::draw(3),
                    Effect::seq(vec![
                        Effect::Mill {
                            player: PlayerRef::Controller,
                            count: Amount::Fixed(3),
                        }.named("milled"),
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::Target(0)),
                            amount: Amount::Aggregate {
                                over: Objects::named("milled"),
                                what: Aggregate::TotalManaValue,
                            },
                        },
                    ]),
                ])),
            },
        )
        .with_text("When this creature enters, target opponent may have you draw three cards. If the player doesn't, you mill three cards, then this creature deals damage to that player equal to the total mana value of those cards."),
    )
}
