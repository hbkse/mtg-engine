use crate::helpers::*;
use crate::ids::ROOT_MANIPULATION;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Root Manipulation: Until end of turn, creatures you control get +2/+2 and gain menace and "Whenever this creature attacks, you gain 1 life." (A creature with menace can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROOT_MANIPULATION, "Root Manipulation", "{3}{B}{G}").spell(vec![], {
        let yours = || Objects::Matching(creatures_you_control());
        Effect::seq(vec![
            Effect::Pump {
                what: yours(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
            Effect::gain_keyword(yours(), Menace),
            Effect::gain_ability(
                yours(),
                Ability::when_attacks(Effect::gain_life(1))
                    .with_text("Whenever this creature attacks, you gain 1 life."),
            ),
        ])
    })
}
