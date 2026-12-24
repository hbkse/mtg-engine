use crate::helpers::*;
use crate::ids::REACH_OF_BRANCHES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Reach of Branches: Create a 2/5 green Treefolk Shaman creature token.
// Whenever a Forest you control enters, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REACH_OF_BRANCHES, "Reach of Branches", "{4}{G}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Treefolk"])
        .with_ability(
            // Rule 113.6j: it triggers only while this card is in the
            // graveyard; any land with the Forest subtype.
            Ability::triggered_from_graveyard(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .subtype("Forest")
                        .you_control(),
                ),
                None,
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::This)),
                },
            )
            .with_text("Whenever a Forest you control enters, you may return this card from your graveyard to your hand."),
        )
        .spell(
            vec![],
            Effect::create_tokens(token("mor", token_ids::TREEFOLK_SHAMAN), 1),
        )
}
