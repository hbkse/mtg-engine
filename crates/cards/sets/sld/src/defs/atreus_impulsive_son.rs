use crate::helpers::*;
use crate::ids::ATREUS_IMPULSIVE_SON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Atreus, Impulsive Son: Reach
// {3}, {T}: Draw a card for each experience counter you have, then discard a card. Atreus deals 2 damage to each opponent.
// Partner—Father & son (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ATREUS_IMPULSIVE_SON, "Atreus, Impulsive Son", "{1}{U}{R}", &["God", "Archer"], 2, 4)
        .legendary()
        .with_keywords(&[Keyword::Reach, Keyword::Partner])
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::experience(PlayerRef::Controller),
                    },
                    discard(1),
                    each_opponent_damage(2),
                ]),
            )
            .with_text("{3}, {T}: Draw a card for each experience counter you have, then discard a card. Atreus deals 2 damage to each opponent."),
        )
}
