use crate::helpers::*;
use crate::ids::BURNING_SHIELD_ASKARI;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Burning Shield Askari: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// {R}{R}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURNING_SHIELD_ASKARI,
        "Burning Shield Askari",
        "{2}{R}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
    .with_ability(
        Ability::activated(
            vec![mana("{R}{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{R}{R}: This creature gains first strike until end of turn."),
    )
}
