use crate::helpers::*;
use crate::tokens::creature;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Trample},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A 6/6 black Demon creature token with flying, trample and "At the
/// beginning of your upkeep, sacrifice another creature. If you can't, this
/// creature deals 6 damage to you."
pub fn token() -> CardDefinition {
    let others = || ObjectFilter::creature().you_control().other();
    creature("Demon", &[Color::Black], &["Demon"], 6, 6)
        .with_keywords(&[Flying, Trample])
        .with_ability(
            // Rule 701.21a: "if you can't" is having no other creature to
            // sacrifice.
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: count(others()),
                        n: 1,
                    },
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Controller,
                        filter: others(),
                        count: Amount::Fixed(1),
                    },
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::Controller),
                        amount: Amount::Fixed(6),
                    },
                ),
            )
            .with_text("At the beginning of your upkeep, sacrifice another creature. If you can't, this creature deals 6 damage to you."),
        )
}
