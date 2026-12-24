use crate::helpers::*;
use crate::ids::KILLMONGER_RUTHLESS_USURPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Killmonger, Ruthless Usurper: Trample
// Whenever Killmonger attacks, he gets +1/+0 until end of turn for each artifact defending player controls.
// Whenever Killmonger deals combat damage to a player, that player sacrifices an artifact of their choice and you create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KILLMONGER_RUTHLESS_USURPER, "Killmonger, Ruthless Usurper", "{2}{R}", &["Human", "Villain"], 3, 3)
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .controlled_by(ControllerFilter::DefendingPlayer),
            ),
            toughness: Amount::Fixed(0),
        })
        .with_text("Whenever Killmonger attacks, he gets +1/+0 until end of turn for each artifact defending player controls."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Triggering,
                    filter: ObjectFilter::permanent().with_type(CardType::Artifact),
                    count: Amount::Fixed(1),
                },
                Effect::create_tokens(token("msc", token_ids::TREASURE), 1),
            ]),
        )
        .with_text("Whenever Killmonger deals combat damage to a player, that player sacrifices an artifact of their choice and you create a Treasure token."),
    )
}
