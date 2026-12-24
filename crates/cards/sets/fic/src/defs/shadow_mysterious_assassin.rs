use crate::helpers::*;
use crate::ids::SHADOW_MYSTERIOUS_ASSASSIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};

// Shadow, Mysterious Assassin: Deathtouch
// Throw — Whenever Shadow deals combat damage to a player, you may sacrifice another nonland permanent. If you do, draw two cards and each opponent loses life equal to the mana value of the sacrificed permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHADOW_MYSTERIOUS_ASSASSIN, "Shadow, Mysterious Assassin", "{2}{B}", &["Human", "Assassin"], 3, 3)
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: nonland_permanent().other(),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::draw(2),
                    // Rule 608.2h: its mana value as it last existed on the
                    // battlefield (ruling).
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::Quantity {
                            of: Objects::named("paid"),
                            what: Quantity::ManaValue,
                        },
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Throw — Whenever Shadow deals combat damage to a player, you may sacrifice another nonland permanent. If you do, draw two cards and each opponent loses life equal to the mana value of the sacrificed permanent."),
    )
}
