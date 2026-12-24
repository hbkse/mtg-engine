use crate::helpers::*;
use crate::ids::WANDERWINE_FAREWELL;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wanderwine Farewell: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Return one or two target nonland permanents to their owners' hands. Then if you control a Merfolk, create a 1/1 white and blue Merfolk creature token for each permanent returned to its owner's hand this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WANDERWINE_FAREWELL, "Wanderwine Farewell", "{5}{U}{U}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Merfolk"])
        .with_keywords(&[Convoke])
        .spell(
            vec![
                TargetSpec::object(nonland_permanent()),
                TargetSpec::object(nonland_permanent()).optional(),
            ],
            Effect::seq(vec![
                // "Returned this way": the count the return moved.
                Effect::ReturnToHand(Objects::EachTarget).named("returned"),
                Effect::when(
                    you_control_one(ObjectFilter::permanent().you_control().subtype("Merfolk")),
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("ecl", token_ids::MERFOLK_1_1_WHITE_BLUE)),
                        count: Amount::named("returned"),
                        tapped: false,
                        counters: vec![],
                        attached_to: None,
                    },
                ),
            ]),
        )
}
