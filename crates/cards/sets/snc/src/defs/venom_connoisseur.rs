use crate::helpers::*;
use crate::ids::VENOM_CONNOISSEUR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Venom Connoisseur: Alliance — Whenever another creature you control enters, this creature gains deathtouch until end of turn. If this is the second time this ability has resolved this turn, all creatures you control gain deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENOM_CONNOISSEUR,
        "Venom Connoisseur",
        "{1}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::enters(creatures_you_control().other()),
        vec![],
        Effect::seq(vec![
            Effect::gain_ability(Objects::This, *Box::new(Ability::Keyword(Deathtouch))),
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::ThisAbilityResolutionsThisTurn,
                    n: 2,
                },
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Deathtouch),
            ),
        ]),
    ).with_text("Alliance — Whenever another creature you control enters, this creature gains deathtouch until end of turn. If this is the second time this ability has resolved this turn, all creatures you control gain deathtouch until end of turn."))
}
