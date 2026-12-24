use crate::helpers::*;
use crate::ids::HEXGOLD_SLITH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Hexgold Slith: When this creature enters, you get {E}{E} (two energy counters).
// Whenever this creature attacks, you may pay {E}{E}. If you do, it gains first strike until end of turn.
// Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEXGOLD_SLITH, "Hexgold Slith", "{1}{W}", &["Slith"], 2, 1)
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
                .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy {
                        amount: Amount::Fixed(2),
                    },
                    then: Some(Box::new(Effect::gain_keyword(
                        Objects::This,
                        Keyword::FirstStrike,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature attacks, you may pay {E}{E}. If you do, it gains first strike until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("Whenever this creature deals combat damage to a player, put a +1/+1 counter on it."),
        )
}
