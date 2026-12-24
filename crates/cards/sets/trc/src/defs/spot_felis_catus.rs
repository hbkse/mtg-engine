use crate::helpers::*;
use crate::ids::SPOT_FELIS_CATUS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spot, Felis catus: Whenever Spot or another nontoken legendary permanent you control enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// {4}, Sacrifice a Food: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPOT_FELIS_CATUS, "Spot, Felis catus", "{2}{W}", &["Cat"], 1, 1)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::enters(
                        ObjectFilter::permanent()
                            .supertype(Supertype::Legendary)
                            .token(false)
                            .you_control()
                            .other(),
                    ),
                ]),
                vec![],
                Effect::create_tokens(token("trc", token_ids::FOOD), 1),
            )
            .with_text("Whenever Spot or another nontoken legendary permanent you control enters, create a Food token."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{4}"),
                    Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control()),
                ],
                vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{4}, Sacrifice a Food: Destroy target artifact."),
        )
}
