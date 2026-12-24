use crate::helpers::*;
use crate::ids::FEMEREF_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Femeref Knight: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// {W}: This creature gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEMEREF_KNIGHT,
        "Femeref Knight",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Vigilance),
        )
        .with_text("{W}: This creature gains vigilance until end of turn."),
    )
}
