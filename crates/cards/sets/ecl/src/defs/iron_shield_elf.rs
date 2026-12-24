use crate::ids::IRON_SHIELD_ELF;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Iron-Shield Elf: Discard a card: This creature gains indestructible until end of turn. Tap it. (Damage and effects that say "destroy" don't destroy it. If its toughness is 0 or less, it still dies.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_SHIELD_ELF,
        "Iron-Shield Elf",
        "{1}{B}",
        &["Elf", "Warrior"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("Discard a card: This creature gains indestructible until end of turn. Tap it."),
    )
}
