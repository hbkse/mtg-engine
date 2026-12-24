use crate::ids::JIRINA_DAUNTLESS_GENERAL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Jirina, Dauntless General: When Jirina enters, exile target player's graveyard.
// Sacrifice Jirina: Humans you control gain hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    let humans = || Objects::Matching(ObjectFilter::permanent().subtype("Human").you_control());
    CardDefinition::creature(
        JIRINA_DAUNTLESS_GENERAL,
        "Jirina, Dauntless General",
        "{W}{B}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
            )),
        )
        .with_text("When Jirina enters, exile target player's graveyard."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(humans(), Keyword::Hexproof),
                Effect::gain_keyword(humans(), Keyword::Indestructible),
            ]),
        )
        .with_text("Sacrifice Jirina: Humans you control gain hexproof and indestructible until end of turn."),
    )
}
