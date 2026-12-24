use crate::helpers::*;
use crate::ids::SEARING_SPEAR_ASKARI;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Searing Spear Askari: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// {1}{R}: This creature gains menace until end of turn. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEARING_SPEAR_ASKARI,
        "Searing Spear Askari",
        "{2}{R}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Menace),
        )
        .with_text("{1}{R}: This creature gains menace until end of turn."),
    )
}
