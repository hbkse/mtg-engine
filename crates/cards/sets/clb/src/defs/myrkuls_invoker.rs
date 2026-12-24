use crate::helpers::*;
use crate::ids::MYRKULS_INVOKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Myrkul's Invoker: Psychic Blades — {8}: Creatures you control get +2/+0 and gain menace until end of turn. (A creature with menace can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYRKULS_INVOKER, "Myrkul's Invoker", "{2}{B}", &["Cat", "Rogue"], 2, 3).with_ability(
    Ability::activated(
        vec![mana("{8}")],
        vec![],
        Effect::seq(vec![
            pump_all(creatures_you_control(), Amount::Fixed(2)),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Menace),
        ]),
    )
    .with_text("Psychic Blades — {8}: Creatures you control get +2/+0 and gain menace until end of turn."),
)
}
