use crate::helpers::*;
use crate::ids::VISAGE_BANDIT;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Visage Bandit: You may have this creature enter as a copy of a creature you control, except it's a Shapeshifter Rogue in addition to its other types.
// Plot {2}{U} (You may pay {2}{U} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VISAGE_BANDIT,
        "Visage Bandit",
        "{3}{U}",
        &["Shapeshifter", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: creatures_you_control(),
        except: CopyExceptions {
            add_subtypes: strings(&["Shapeshifter", "Rogue"]),
            ..Default::default()
        },
        then: None,
    }))
    .with_ability(Ability::plot("{2}{U}"))
}
