use crate::helpers::*;
use crate::ids::BRIMSTONE_ROUNDUP;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Brimstone Roundup: Whenever you cast your second spell each turn, create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
// Plot {2}{R} (You may pay {2}{R} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BRIMSTONE_ROUNDUP, "Brimstone Roundup", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
                vec![],
                create_mercenary(Amount::Fixed(1)),
            )
            .with_text("Whenever you cast your second spell each turn, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\""),
        )
        .with_ability(Ability::plot("{2}{R}"))
}
