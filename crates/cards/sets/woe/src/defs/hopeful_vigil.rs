use crate::helpers::*;
use crate::ids::HOPEFUL_VIGIL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hopeful Vigil: When this enchantment enters, create a 2/2 white Knight creature token with vigilance.
// When this enchantment is put into a graveyard from the battlefield, scry 2.
// {2}{W}: Sacrifice this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HOPEFUL_VIGIL, "Hopeful Vigil", "{1}{W}")
        .with_ability(Ability::when_enters(Effect::create_tokens(
            token("woe", token_ids::KNIGHT_2_2_WHITE_VIGILANCE),
            1,
        ))
        .with_text("When this enchantment enters, create a 2/2 white Knight creature token with vigilance."))
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::scry(2),
            )
            .with_text("When this enchantment is put into a graveyard from the battlefield, scry 2."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}")],
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("{2}{W}: Sacrifice this enchantment."),
        )
}
