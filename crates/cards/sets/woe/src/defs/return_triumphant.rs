use crate::helpers::*;
use crate::ids::RETURN_TRIUMPHANT;
use crate::token_ids::YOUNG_HERO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Return Triumphant: Return target creature card with mana value 3 or less from your graveyard to the battlefield. Create a Young Hero Role token attached to it. (Enchanted creature has "Whenever this creature attacks, if its toughness is 3 or less, put a +1/+1 counter on it." If you put another Role on the creature later, put this one into the graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RETURN_TRIUMPHANT, "Return Triumphant", "{1}{W}").spell(
        vec![TargetSpec::object(
            creature_card_in_your_graveyard().max_mana_value(3),
        )],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            }
            .named("entered"),
            // Rule 400.7j: "it" is the permanent the card became.
            create_role(YOUNG_HERO, Objects::named("entered")),
        ]),
    )
}
