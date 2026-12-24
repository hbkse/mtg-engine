use crate::helpers::*;
use crate::ids::THOUGHTCUTTER_AGENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Thoughtcutter Agent: {U}{B}, {T}: Target player loses 1 life and reveals their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHTCUTTER_AGENT,
        "Thoughtcutter Agent",
        "{U}{B}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{U}{B}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                lose(1, PlayerRef::Target(0)),
                Effect::Reveal(Objects::Matching(
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
                )),
            ]),
        )
        .with_text("{U}{B}, {T}: Target player loses 1 life and reveals their hand."),
    )
}
