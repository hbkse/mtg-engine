use crate::helpers::*;
use crate::ids::METALHEAD;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Metalhead: When Metalhead enters, return up to one other target artifact or creature to its owner's hand.
// {R}, Sacrifice another artifact: Put a +1/+1 counter on Metalhead. He gains menace and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(METALHEAD, "Metalhead", "{4}{U}", &["Robot", "Turtle"], 4, 4)
        .also_type(CardType::Artifact)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(artifact_or_creature()).other().optional()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When Metalhead enters, return up to one other target artifact or creature to its owner's hand."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{R}"),
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .other(),
                    ),
                ],
                vec![],
                Effect::seq(vec![
                    plus_one_counter(Objects::This),
                    Effect::gain_keyword(Objects::This, Menace),
                    Effect::gain_keyword(Objects::This, Haste),
                ]),
            )
            .with_text("{R}, Sacrifice another artifact: Put a +1/+1 counter on Metalhead. He gains menace and haste until end of turn."),
        )
}
