use crate::ids::RADIANT_LOTUS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Radiant Lotus: {T}, Sacrifice one or more artifacts: Choose a color. Target player adds three mana of the chosen color for each artifact sacrificed this way. (Activate only as an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RADIANT_LOTUS, "Radiant Lotus", "{6}").with_ability(
        // Rule 605.1a: it targets, so it isn't a mana ability and uses the
        // stack; 701.21a: Radiant Lotus may be among the artifacts.
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::sacrifice_any_number(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
            ],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseColor,
                // "Target player adds": that player's pool (106.4).
                Effect::ForEachPlayer {
                    players: PlayerRef::Target(0),
                    effect: Box::new(Effect::produce(ManaProduce::ChosenColor {
                        count: Amount::Scaled(
                            Box::new(Amount::Aggregate {
                                over: Objects::PaidForCost,
                                what: Aggregate::Count,
                            }),
                            3,
                        ),
                    })),
                },
            ]),
        )
        .with_text("{T}, Sacrifice one or more artifacts: Choose a color. Target player adds three mana of the chosen color for each artifact sacrificed this way."),
    )
}
