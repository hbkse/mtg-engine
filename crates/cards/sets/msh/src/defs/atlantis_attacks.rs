use crate::helpers::*;
use crate::ids::ATLANTIS_ATTACKS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Atlantis Attacks: Teamwork 4 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 4 or more.)
// Choose one. If this spell was cast using teamwork, choose both instead.
// • Target player creates a 6/5 blue Leviathan creature token with hexproof.
// • Return one or two target nonland permanents to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ATLANTIS_ATTACKS, "Atlantis Attacks", "{5}{U}{U}")
        .with_ability(Ability::teamwork(4))
        .modal(vec![
            (
                vec![TargetSpec::player()],
                Effect::CreateTokens {
                    player: PlayerRef::Target(0),
                    token: Box::new(token("msh", token_ids::LEVIATHAN_6_5_BLUE)),
                    count: Amount::Fixed(1),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            ),
            (
                vec![
                    TargetSpec::object(nonland_permanent()),
                    TargetSpec::object(nonland_permanent()).optional(),
                ],
                Effect::ReturnToHand(Objects::EachTarget),
            ),
        ])
        .choosing_with_teamwork(2)
}
