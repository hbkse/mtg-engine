use crate::helpers::*;
use crate::ids::TIN_STREET_DODGER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tin Street Dodger: Haste
// {R}: This creature can't be blocked this turn except by creatures with defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIN_STREET_DODGER,
        "Tin Street Dodger",
        "{R}",
        &["Goblin", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::restrict(
                Objects::This,
                Restriction::CantBeBlockedBy(
                    ObjectFilter::creature().without_keyword(Keyword::Defender),
                ),
            ),
        )
        .with_text(
            "{R}: This creature can't be blocked this turn except by creatures with defender.",
        ),
    )
}
