use crate::helpers::*;
use crate::ids::CUNNING_COYOTE;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Cunning Coyote: Haste
// When this creature enters, another target creature you control gets +1/+1 and gains haste until end of turn.
// Plot {1}{R} (You may pay {1}{R} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CUNNING_COYOTE, "Cunning Coyote", "{1}{R}", &["Coyote"], 2, 2)
        .with_keywords(&[Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control().other())],
                pump_and_grant(0, 1, 1, Haste),
            )
            .with_text("When this creature enters, another target creature you control gets +1/+1 and gains haste until end of turn."),
        )
        .with_ability(Ability::plot("{1}{R}"))
}
