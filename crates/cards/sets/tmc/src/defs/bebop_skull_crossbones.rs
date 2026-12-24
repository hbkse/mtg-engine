use crate::helpers::*;
use crate::ids::BEBOP_SKULL_CROSSBONES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Bebop, Skull & Crossbones: Partner with Rocksteady, Mutant Marauder (When this creature enters, target player may put Rocksteady into their hand from their library, then shuffle.)
// Deathtouch
// Whenever Bebop deals combat damage to a player, you may draw X cards, where X is the number of counters on Bebop. If you do, you lose X life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEBOP_SKULL_CROSSBONES,
        "Bebop, Skull & Crossbones",
        "{1}{B}",
        &["Boar", "Mutant"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .partner_with("Rocksteady, Mutant Marauder")
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // X is calculated only once (the ruling).
                    Effect::SetX(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::TotalCounters,
                    }),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::X,
                    },
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::X,
                    },
                ])),
            },
        )
        .with_text("Whenever Bebop deals combat damage to a player, you may draw X cards, where X is the number of counters on Bebop. If you do, you lose X life."),
    )
}
