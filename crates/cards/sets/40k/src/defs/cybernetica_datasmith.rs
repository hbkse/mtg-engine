use crate::helpers::*;
use crate::ids::CYBERNETICA_DATASMITH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Cybernetica Datasmith: Protection from Robots
// Field Reprogramming — {U}, {T}: Target player draws a card. Another target player creates a 4/4 colorless Robot artifact creature token with "This token can't block."
pub fn card() -> CardDefinition {
    CardDefinition::creature(CYBERNETICA_DATASMITH, "Cybernetica Datasmith", "{1}{U}{B}", &["Human", "Artificer"], 0, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).subtype("Robot")))
        .with_ability(
            Ability::activated(
                vec![mana("{U}"), Cost::Tap],
                vec![TargetSpec::player(), TargetSpec::player().different_from_target(0)],
                Effect::seq(vec![
                    Effect::DrawCards { player: PlayerRef::Target(0), count: Amount::Fixed(1) },
                    Effect::create_tokens_for(PlayerRef::Target(1), token("40k", token_ids::ROBOT_4_4_COLORLESS), Amount::Fixed(1)),
                ]),
            )
            .with_text("Field Reprogramming — {U}, {T}: Target player draws a card. Another target player creates a 4/4 colorless Robot artifact creature token with \"This token can't block.\""),
        )
}
