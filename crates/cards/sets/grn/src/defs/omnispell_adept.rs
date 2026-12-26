use crate::helpers::*;
use crate::ids::OMNISPELL_ADEPT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Omnispell Adept: {2}{U}, {T}: You may cast an instant or sorcery spell from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OMNISPELL_ADEPT,
        "Omnispell Adept",
        "{4}{U}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}"), Cost::Tap],
            vec![],
            // Rules 608.2g / 601.3: one choice, judged on the spell as cast.
            Effect::may_cast(Objects::Matching(ObjectFilter::card_in_hand().you_own()), true)
                .casting_spells(ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery])),
        )
        .with_text("{2}{U}, {T}: You may cast an instant or sorcery spell from your hand without paying its mana cost."),
    )
}
